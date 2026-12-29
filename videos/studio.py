"""Shows results the app really made in its window, and takes pictures of them.
Usage: python videos/studio.py RESULTS.json

RESULTS.json is a list of what was asked and what came back. The window loads
it as a saved chat, the same way it brings back any chat after a restart."""
import atexit, json, os, pathlib, re, shutil, subprocess, sys, tempfile
from playwright.sync_api import sync_playwright

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent
WORK = HERE / "work"
items = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
tmp = pathlib.Path(tempfile.mkdtemp(prefix="fenvyr-studio-")).resolve()
atexit.register(shutil.rmtree, tmp, True)
project, home, pictures = tmp / "lantern", tmp / "home", tmp / "Fenvyr"
shutil.copytree(ROOT / "examples" / "lantern", project, ignore=shutil.ignore_patterns("target", ".fenvyr"))
(home / "chats").mkdir(parents=True)
pictures.mkdir()
made = pathlib.Path.home() / "Fenvyr"
for i in items:
    for n in [i["result"].get("name")] + [s["name"] for s in i.get("shots", [])]:
        if n:
            shutil.copy2(made / n, pictures / n)
for k, i in enumerate(items):
    one = {"id": f"{k:012d}", "title": i["text"].split(" ", 1)[1].split(" --")[0].capitalize(), "project": str(project), "updated": f"2026-01-01T00:0{k}:00Z", "items": [i]}
    (home / "chats" / f"{one['id']}.json").write_text(json.dumps(one), encoding="utf-8")
env = {**os.environ, "FENVYR_NO_BROWSER": "1", "FENVYR_HOME": str(home), "FENVYR_GALLERY": str(pictures)}
p = subprocess.Popen([str(ROOT / "dist" / "fenvyr.exe"), "app", str(project)], stdout=subprocess.PIPE, encoding="utf-8", env=env)
atexit.register(p.kill)
url = next(m.group(0) for m in (re.search(r"http://\S+", l) for l in p.stdout) if m)
with sync_playwright() as w:
    b = w.chromium.launch(channel="msedge")  # plays H.264
    pg = b.new_page(viewport={"width": 1360, "height": 850}, device_scale_factor=2, color_scheme="dark")
    problems = []
    pg.on("pageerror", lambda e: problems.append(str(e)))
    pg.goto(url)
    pg.wait_for_selector("text=On this computer")
    pg.evaluate("document.querySelectorAll('#chats time').forEach(t => t.textContent = 'now')")
    # The private folder name of this computer is not worth showing.
    hide = f"""() => {{ const w = document.createTreeWalker(document.body, 4); let n; while (n = w.nextNode()) if (n.data.includes({json.dumps(str(pictures))})) n.data = n.data.replaceAll({json.dumps(str(pictures))}, 'your Fenvyr folder'); document.querySelectorAll('#chats time').forEach(t => t.textContent = 'now') }}"""
    for k, i in enumerate(items):
        pg.click(f"#chats .line >> text={i['text'].split(' ', 1)[1].capitalize()[:24]}")
        pg.wait_for_selector("figure img, figure video")
        pg.wait_for_selector(".coming", state="detached", timeout=30000)
        pg.wait_for_timeout(500)
        pg.evaluate(hide)
        if i["method"] == "video":
            v = pg.locator(".turn > figure video, .turn figure:not(.strip figure) video").last
            v.scroll_into_view_if_needed()
            pg.evaluate("document.querySelector('.turn video').pause()")
            pg.wait_for_timeout(500)
            r = v.bounding_box()
            (WORK / "hole.json").write_text(json.dumps({"x": r["x"], "y": r["y"], "w": r["width"], "h": r["height"]}))
            print("the film plays at", r)
        pg.screenshot(path=str(WORK / f"app_{['image', 'edit', 'film'][k]}.png"))
    pg.click("#made")
    pg.wait_for_selector(".grid img")
    pg.wait_for_timeout(1200)
    pg.evaluate(hide)
    pg.screenshot(path=str(WORK / "app_gallery.png"))
    b.close()
p.kill()
p.wait()
print("page problems:", problems or "none")
