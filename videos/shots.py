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
# A settings folder of its own, so your chats are not touched. Models are hard links: no copy.
real, home = pathlib.Path.home() / ".fenvyr", tmp / "home"
(home / "models").mkdir(parents=True)
for m in (real / "models").glob("*.gguf"):
    os.link(m, home / "models" / m.name)
shutil.copytree(real / "runtime", home / "runtime")
env = {**os.environ, "FENVYR_NO_BROWSER": "1", "FENVYR_HOME": str(home), "FENVYR_GALLERY": GALLERY or str(tmp / "gallery")}
p = subprocess.Popen([str(BIN / "fenvyr.exe"), "app", str(tmp / "shop")], stdout=subprocess.PIPE, encoding="utf-8", env=env)
atexit.register(shutil.rmtree, tmp, True)
atexit.register(p.kill)
url = next(m.group(0) for m in (re.search(r"http://\S+", l) for l in p.stdout) if m)
problems = []
with sync_playwright() as w:
    b = w.chromium.launch()
    pg = b.new_page(viewport={"width": 1360, "height": 850}, device_scale_factor=1.5, color_scheme="dark")
    pg.on("pageerror", lambda e: problems.append(str(e)))
    pg.on("console", lambda m: problems.append(m.text) if m.type == "error" and "400" not in m.text else None)

    def idle():
        pg.wait_for_timeout(120)
        pg.wait_for_selector("#stop", state="hidden", timeout=400000)
        pg.wait_for_timeout(350)

    def shot(name):
        # The temporary path is not worth showing.
        pg.screenshot(path=str(WORK / f"app_{name}.png"))

    def say(t):
        pg.fill("#q", t)
        pg.press("#q", "Enter")
        idle()

    pg.goto(url)
    pg.wait_for_selector("text=On this computer")
    shot("start")
    pg.fill("#q", "/")
    shot("menu")
    pg.fill("#q", "")
    pg.click("#access")
    shot("allow")
    pg.click("#ask button.solid")
    pg.wait_for_selector("text=Builds allowed")
    pg.click("#ideas >> text=Find and fix")
    pg.wait_for_timeout(1500)
    shot("working")
    idle()
    shot("fix")
    say("/errors")
    pg.click("#log button.f >> nth=-1")
    pg.wait_for_selector(".src .here")
    shot("file")
    pg.click("#pclose")
    pg.click("#new")
    say("/sightaud")
    shot("audit")
    pg.click("#plug")
    pg.wait_for_selector(".switch")
    shot("plugins")
    if GALLERY:
        pg.click("#new")
        names = sorted(f.name for f in pathlib.Path(GALLERY).glob("*.png"))[:3]
        pg.fill("#q", "/video 6s Test film --pictures " + ",".join(names))
        pg.press("#q", "Enter")
        idle()
        pg.wait_for_selector("figure video")
        pg.wait_for_timeout(1200)
        shot("video")
        pg.click("#made")
        pg.wait_for_selector(".grid img")
        pg.wait_for_timeout(700)
        shot("gallery")
    # A chat must come back after it is left, and after the page is loaded again.
    pg.reload()
    pg.wait_for_selector("#chats .line")
    kept = pg.locator("#chats .line").count()
    pg.click("#chats .line >> nth=-1")
    pg.wait_for_selector(".user")
    came_back = pg.locator(".user").count()
    pg.wait_for_selector("text=On this computer")
    pg.set_viewport_size({"width": 390, "height": 760})
    pg.emulate_media(color_scheme="light")
    pg.evaluate("document.body.classList.add('closed')")
    pg.wait_for_timeout(200)
    wide = pg.evaluate("document.documentElement.scrollWidth > innerWidth")
    shot("narrow")
    pg.set_viewport_size({"width": 1360, "height": 850})
    pg.evaluate("document.body.classList.remove('closed')")
    shot("light")
    # Another project opens from its path.
    pg.click("#openp")
    pg.fill("#ask input", str(tmp / "nothing-here"))
    pg.click("#ask button.solid")
    pg.wait_for_selector("#ask >> text=There is no folder")
    pg.fill("#ask input", str(tmp / "price"))
    pg.keyboard.press("Enter")
    pg.wait_for_selector("#where >> text=price")
    pg.wait_for_selector("text=On this computer")
    shot("project")
    b.close()
p.kill()
p.wait()
print("page problems:", problems or "none", "| chats kept:", kept, "| messages back:", came_back, "| sideways scrolling on a narrow window:", wide)
