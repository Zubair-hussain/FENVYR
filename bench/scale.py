"""Times the engine on one large project. Usage: python bench/scale.py FOLDER"""
import json, os, pathlib, shutil, subprocess, sys, time

root = pathlib.Path(sys.argv[1]).resolve()
exe = os.environ.get("FENVYR_ENGINE") or str(pathlib.Path(__file__).resolve().parent.parent / "dist" / ("fenvyr-engine" + (".exe" if os.name == "nt" else "")))
index = root / ".fenvyr" / "index.bin"
if index.exists():
    index.unlink()
p = subprocess.Popen([exe, "--root", str(root), "serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, encoding="utf-8")


