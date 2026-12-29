"""Uses the app window like a person would and takes real pictures of it.
Usage: python videos/shots.py [FOLDER WITH PICTURES] [FOLDER WITH THE PROGRAMS]"""
import atexit, os, pathlib, re, shutil, subprocess, sys, tempfile
from playwright.sync_api import sync_playwright

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent
WORK = HERE / "work"
WORK.mkdir(exist_ok=True)
GALLERY = sys.argv[1] if len(sys.argv) > 1 else ""
BIN = pathlib.Path(sys.argv[2]) if len(sys.argv) > 2 else ROOT / "dist"
tmp = pathlib.Path(tempfile.mkdtemp(prefix="fenvyr-shots-"))
shutil.copytree(ROOT / "examples" / "shop", tmp / "shop", ignore=shutil.ignore_patterns("target"))
shutil.copytree(ROOT / "examples" / "api", tmp / "shop" / "web")
shutil.copytree(ROOT / "examples" / "price", tmp / "price")
