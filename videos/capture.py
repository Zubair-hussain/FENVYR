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


def cap(key, folder, *args, stdin=None):
    r = subprocess.run([str(EXE), *args], cwd=tmp / folder if folder else tmp, capture_output=True, encoding="utf-8", input=stdin, timeout=170)
    text = r.stdout.replace("\t", "    ")
    for shown in (str(tmp) + os.sep, str(tmp).replace("\\", "\\\\") + "\\\\"):
        text = text.replace(shown, "C:\\code\\")
    out[key] = text.rstrip().split("\n")
    print(f"--- {key} (exit {r.returncode})\n" + "\n".join(out[key][:40]))


cap("index", "shop", "index")
cap("untrusted", "shop", "errors")
cap("trust", "shop", "trust")
cap("errors", "shop", "errors")
cap("fix_all", "shop", "fix", "--all")
cap("undo", "shop", "undo")
subprocess.run([str(EXE), "trust"], cwd=tmp / "price", capture_output=True)
r = subprocess.run(["node", "price.test.js"], cwd=tmp / "price", capture_output=True, encoding="utf-8")
out["test_before"] = [l.replace(str(tmp) + os.sep, "C:\\code\\") for l in r.stderr.split("\n") if l.strip() and "node:internal" not in l][:6]
cap("fix_run", "price", "fix", "--run", "node price.test.js")
r = subprocess.run(["node", "price.test.js"], cwd=tmp / "price", capture_output=True, encoding="utf-8")
out["test_after"] = (r.stdout or r.stderr).strip().split("\n")[:4]
print("test after:", out["test_after"])
cap("audit", "api", "sightaud")
shutil.copytree(ROOT / "examples" / "shop", tmp / "shop2")
cap("explain", "shop2", "explain", "src/main.rs:13")
cap("docs", "shop2", "docs", "E0382")
if len(sys.argv) > 1:
    big = sys.argv[1]
    cap("big_search", "", "--root", big, "find", "ReadMIMEHeader", "--limit", "8")
    cap("big_index", "", "--root", big, "index")
for n in ("shop", "price", "shop2"):
    subprocess.run([str(EXE), "untrust"], cwd=tmp / n, capture_output=True)
