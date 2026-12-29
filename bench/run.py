"""Runs FenvyrBench against the local engine. Usage:

  python bench/run.py [--split practice|heldout] [--model NAME] [--methods patch,context] [--only NAME] [--out FILE]

Detection and repair are scored apart. A repair counts only if the hidden test
passes, so an answer that merely satisfies the visible check is reported as wrong.
"""
import argparse, json, os, pathlib, shutil, subprocess, sys, tempfile, time

sys.path.insert(0, str(pathlib.Path(__file__).parent))
from tasks import T

ROOT = pathlib.Path(__file__).resolve().parent.parent
EXE = ".exe" if os.name == "nt" else ""
FILES = {"javascript": "task.js", "python": "task.py", "rust": "src/lib.rs", "go": "task.go"}


def tool(name):
    home = pathlib.Path.home()
    for d in [*home.glob("sdk/go*/bin"), home / ".cargo/bin"]:
        if (d / (name + EXE)).is_file():
            return str(d / (name + EXE))
    return shutil.which(name) or name


def test_file(lang, body):
    if lang == "javascript":
        return "task.test.js", "const assert = require('node:assert');\nconst m = require('./task.js');\n" + body + "\n", "node task.test.js"
    if lang == "python":
        return "test_task.py", "import sys\nsys.dont_write_bytecode = True\nimport task as m\n" + body.replace("; ", "\n") + "\n", "python test_task.py"
    if lang == "rust":
        return "tests/task_test.rs", "use task::*;\n#[test]\nfn works() {\n    " + body + "\n}\n", "cargo test -q --offline"
    return "task_test.go", 'package task\n\nimport "testing"\n\nfunc TestTask(t *testing.T) {\n\t' + body + "\n}\n", "go test ./..."


def write(d, name, text):
    p = d / name
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(text, encoding="utf-8", newline="\n")


def hidden_passes(d, t):
    name, text, cmd = test_file(t["lang"], t["visible"] + "\n" + t["hidden"])
    write(d, name, text)
    argv = cmd.split()
    env = {**os.environ, "GOTOOLCHAIN": "local", "CARGO_TARGET_DIR": str(d / "target")}
    try:
        return subprocess.run([tool(argv[0]), *argv[1:]], cwd=d, capture_output=True, timeout=120, env=env).returncode == 0
    except subprocess.TimeoutExpired:
        return False


class Engine:
    def __init__(self, root, home):
        exe = os.environ.get("FENVYR_ENGINE") or str(ROOT / "dist" / ("fenvyr-engine" + EXE))
        self.p = subprocess.Popen([exe, "--root", str(root), "serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, encoding="utf-8", env={**os.environ, "FENVYR_HOME": str(home)})
        self.n = 0

    def call(self, method, **params):
        self.n += 1
        self.p.stdin.write(json.dumps({"id": self.n, "method": method, "params": params}) + "\n")
        self.p.stdin.flush()
        for line in self.p.stdout:
            v = json.loads(line)
            if "result" in v:
                return v["result"]
            if "error" in v:
                raise RuntimeError(v["error"])
        raise RuntimeError("the engine stopped")


def validate():
    """Every task must really be broken before Fenvyr sees it."""
    from concurrent.futures import ThreadPoolExecutor

    def one(t):
        d = pathlib.Path(tempfile.mkdtemp(prefix="fenvyrbench-check-"))
        write(d, FILES[t["lang"]], t["code"])
        if t["lang"] == "rust":
            write(d, "Cargo.toml", '[package]\nname = "task"\nversion = "0.1.0"\nedition = "2021"\n')
        if t["lang"] == "go":
            write(d, "go.mod", "module task\n\ngo 1.21\n")
        broken = not hidden_passes(d, t)
        shutil.rmtree(d, ignore_errors=True)
        return broken
    with ThreadPoolExecutor(4) as ex:
        bad = [t["name"] for t, broken in zip(T, ex.map(one, T)) if not broken]
    print(f"{len(T) - len(bad)} of {len(T)} tasks are really broken at the start.", "Not broken: " + ", ".join(bad) if bad else "")
    return bool(bad)


def main():
    a = argparse.ArgumentParser()
    a.add_argument("--split", default="practice")
    a.add_argument("--model", default="")
    a.add_argument("--methods", default="")
    a.add_argument("--only", default="", help="part of a task name, or a language")
    a.add_argument("--out", default="")
    a.add_argument("--validate", action="store_true", help="only prove that every task starts out broken")
    a = a.parse_args()
    if a.validate:
        sys.exit(validate())
    tasks = [t for t in T if t["split"] == a.split and (a.only in t["name"] or a.only == t["lang"])]
    real = pathlib.Path(os.environ.get("FENVYR_HOME") or pathlib.Path.home() / ".fenvyr")
    work = pathlib.Path(tempfile.mkdtemp(prefix="fenvyrbench-"))
    # One project folder is reused, so the model is loaded only once. Its own
    # settings folder keeps the benchmark out of the user's list of trusted folders.
    home, proj = work / "home", work / "project"
    proj.mkdir()
    home.mkdir()
    (home / "models").mkdir()
    for m in (real / "models").glob("*.gguf"):
        os.link(m, home / "models" / m.name)
    e, rows = Engine(proj, home), []
    e.call("trust")
    for t in tasks:
        for p in proj.iterdir():
            if p.name in (".fenvyr", "target"):
                continue
            shutil.rmtree(p) if p.is_dir() else p.unlink()
        write(proj, FILES[t["lang"]], t["code"])
        if t["lang"] == "rust":
            write(proj, "Cargo.toml", '[package]\nname = "task"\nversion = "0.1.0"\nedition = "2021"\n')
        if t["lang"] == "go":
            write(proj, "go.mod", "module task\n\ngo 1.21\n")
        params = {"model": a.model, "methods": a.methods}
        if t["kind"] == "test":
            name, text, cmd = test_file(t["lang"], t["visible"])
            write(proj, name, text)
            params["run"] = cmd
        row = {k: t[k] for k in ("name", "lang", "kind")}
        start = time.time()
        try:
            if t["kind"] == "check":
                errs = [d for d in e.call("errors")["diagnostics"] if d["severity"] == "error"]
                row["found"] = any(abs(d["line"] - t["line"]) <= 1 for d in errs)
                params["all"] = True
            r = e.call("fix", **params)
            if t["kind"] == "test":
                row["found"] = bool(r["results"]) and any(x["target"]["file"] == FILES[t["lang"]] and abs(x["target"]["line"] - t["line"]) <= 4 for x in r["results"])
            row["claimed"] = r["total"] > 0 and r["fixed"] == r["total"] or any(x["fixed"] for x in r["results"][-1:])
            row["methods"] = [m["method"] for x in r["results"] for m in x["attempts"] if m["ok"]]
            row["reasons"] = [m["method"] + ": " + m["reason"][:160] for x in r["results"] for m in x["attempts"] if not m["ok"]]
        except RuntimeError as x:
            row.update(found=row.get("found", False), claimed=False, methods=[], reasons=[str(x)[:200]])
        row["seconds"] = round(time.time() - start, 1)
        row["correct"] = hidden_passes(proj, t)
        rows.append(row)
        print(f"{'ok ' if row['correct'] else 'BAD'} {row['lang']:<11}{row['name']:<18} found={row['found']!s:<6} claimed={row['claimed']!s:<6} {row['seconds']:>5}s {','.join(row['methods'])}  {'' if row['correct'] else ' | '.join(row['reasons'])[:230]}", flush=True)
    e.p.stdin.close()
    e.p.wait(timeout=30)
    n = len(rows)
    s = {"split": a.split, "model": a.model or "largest installed", "methods": a.methods or "all", "tasks": n, "found": sum(r["found"] for r in rows), "fixed": sum(r["correct"] for r in rows), "wrongly_claimed": sum(r["claimed"] and not r["correct"] for r in rows), "seconds": round(sum(r["seconds"] for r in rows), 1)}
    s["by_language"] = {l: f"{sum(r['correct'] for r in rows if r['lang'] == l)}/{sum(r['lang'] == l for r in rows)}" for l in FILES}
    print(json.dumps(s))
    if a.out:
        pathlib.Path(a.out).write_text(json.dumps({"summary": s, "tasks": rows}, indent=1), encoding="utf-8")
    shutil.rmtree(work, ignore_errors=True)


main()
