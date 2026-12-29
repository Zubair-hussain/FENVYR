"""Records the real terminal interface and draws its screens.
Usage: python videos/terminal.py OUT.png PROJECT COLSxROWS "text" ["text" ...]"""
import html, json, os, pathlib, re, subprocess, sys, tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent


def record(project, size, typed, out, engine=None, show="C:\\code\\shop"):
    env = {**os.environ, "FENVYR_RECORD": str(out), "FENVYR_ROOT": str(project), "FENVYR_SIZE": size, "FENVYR_TYPE": "\n".join(typed), "FENVYR_SHOW": show,
           "FENVYR_ENGINE": str(engine or ROOT / "dist" / "fenvyr-engine.exe")}
    r = subprocess.run(["go", "test", "./internal/tui", "-run", "TestRecord", "-count=1", "-timeout", "60m"], cwd=ROOT / "ui", env=env, capture_output=True, encoding="utf-8")
    if r.returncode:
        raise SystemExit(r.stdout + r.stderr)
    return json.loads(pathlib.Path(out).read_text(encoding="utf-8"))


