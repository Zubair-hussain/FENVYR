"""Times the engine on one large project. Usage: python bench/scale.py FOLDER"""
import json, os, pathlib, shutil, subprocess, sys, time

root = pathlib.Path(sys.argv[1]).resolve()
exe = os.environ.get("FENVYR_ENGINE") or str(pathlib.Path(__file__).resolve().parent.parent / "dist" / ("fenvyr-engine" + (".exe" if os.name == "nt" else "")))
index = root / ".fenvyr" / "index.bin"
if index.exists():
    index.unlink()
p = subprocess.Popen([exe, "--root", str(root), "serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, encoding="utf-8")


def call(label, method, **params):
    t = time.time()
    p.stdin.write(json.dumps({"id": 1, "method": method, "params": params}) + "\n")
    p.stdin.flush()
    for line in p.stdout:
        v = json.loads(line)
        if "result" in v or "error" in v:
            break
    print(f"{label:<34}{time.time() - t:8.2f}s  ", end="")
    if "error" in v:
        print("ERROR", v["error"])
        return {}
    return v["result"]


