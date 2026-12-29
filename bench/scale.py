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


r = call("first index", "index")
print(f"{r['files']} files, {r['lines']} lines, {r['bytes'] / 1e6:.0f} MB, {r['symbols']} symbols, {r['terms']} words")
r = call("index again, nothing changed", "index"); print(f"{r['updated']} updated")
r = call("ranked search", "search", text="where is the http request header parsed", limit=5); print(r["hits"][0]["file"] if r["hits"] else "nothing")
r = call("exact search, rare text", "find", text="ReadMIMEHeader", limit=50); print(len(r["hits"]), "hits")
r = call("exact search, not present", "find", text="zubair_no_such_name", limit=50); print(len(r["hits"]), "hits")
r = call("symbol lookup", "symbol", text="ListenAndServe"); print(len(r["symbols"]), "found")
r = call("audit of everything", "sightaud"); print(sum(r["counts"].values()), "findings", r["counts"])
if os.name == "nt":
    q = subprocess.run(["powershell", "-NoProfile", "-c", f"$p=Get-Process -Id {p.pid}; '{{0:N0}} MB now, {{1:N0}} MB at most' -f ($p.WorkingSet64/1MB),($p.PeakWorkingSet64/1MB)"], capture_output=True, text=True)
    print("memory:", q.stdout.strip())
print("index file:", round(index.stat().st_size / 1e6), "MB")
p.stdin.close()
p.wait()
