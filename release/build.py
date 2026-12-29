"""Builds the files to publish. Usage: python release/build.py"""
import json, pathlib, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "bench"))
from tasks import T

out = ROOT / "release" / "huggingface" / "fenvyrbench"
for split in ("practice", "heldout"):
    rows = [{k: t[k] for k in ("name", "lang", "kind", "line", "code", "visible", "hidden")} for t in T if t["split"] == split]
    (out / f"{split}.jsonl").write_text("".join(json.dumps(r) + "\n" for r in rows), encoding="utf-8", newline="\n")
    print(split, len(rows))

