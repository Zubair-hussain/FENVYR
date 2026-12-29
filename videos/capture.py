"""Records the real output used in the videos. Nothing on screen is made up.

Usage: python videos/capture.py [BIG_PROJECT_FOLDER]
"""
import json, os, pathlib, shutil, subprocess, sys, tempfile

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent
EXE = ROOT / "dist" / "fenvyr.exe"
WORK = HERE / "work"
WORK.mkdir(exist_ok=True)
tmp = pathlib.Path(tempfile.mkdtemp(prefix="fenvyr-video-")).resolve()  # the full name, so it can be replaced below
for n in ("shop", "price", "api"):
    shutil.copytree(ROOT / "examples" / n, tmp / n)
# Without a big project, the recording of it from last time is kept.
old = WORK / "captures.json"
out = json.loads(old.read_text(encoding="utf-8")) if old.exists() else {}


