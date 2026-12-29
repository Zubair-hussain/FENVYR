"""Makes the tutorial videos: python videos/make.py [NUMBER ...]

Needs: pip install kokoro-onnx soundfile playwright, ffmpeg on PATH, and
KOKORO_DIR pointing at the folder with the Kokoro model files. Run capture.py,
shots.py and studio.py first. The voice is computer generated (Kokoro, Apache-2.0).
"""
import json, os, pathlib, re, subprocess, sys, textwrap
from concurrent.futures import ProcessPoolExecutor

HERE = pathlib.Path(__file__).resolve().parent
WORK = HERE / "work"
FPS = 30
VOICE = "am_michael"


def lessons():
    c = json.loads((WORK / "captures.json").read_text(encoding="utf-8"))
    b = {k: json.loads((HERE.parent / "bench" / "results" / f"heldout-{k}.json").read_text(encoding="utf-8"))["summary"] for k in ("1.5b-chain", "1.5b-patch-only", "0.5b-chain")}
    full = b["1.5b-chain"]
    n = full["tasks"]

    def part(key, start=None, count=18, stop=None):
        ls = c[key]
        i = next((k for k, l in enumerate(ls) if start in l), 0) if start else 0
        ls = ls[i:]
        if stop:
            j = next((k for k, l in enumerate(ls) if k and stop in l), len(ls))
            ls = ls[:j]
        return [l for l in ls[:count]]

