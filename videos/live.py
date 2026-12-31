"""Films the real app window at work, for the front page: python videos/live.py
Nothing is staged: it opens the app on a copy of examples/shop, clicks and types.
Waiting for the model is shortened in the film. Writes site/art/app-live.mp4 and its first picture."""
import atexit, io, json, os, pathlib, re, shutil, subprocess, sys, tempfile, time
from PIL import Image, ImageDraw
from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parent.parent
SHOTS = ROOT / "videos" / "work" / "live"
W, H, FPS, WAIT = 1360, 850, 30, 3.2


def record():
    shutil.rmtree(SHOTS, True); SHOTS.mkdir(parents=True, exist_ok=True)
    tmp = pathlib.Path(tempfile.mkdtemp(prefix="fenvyr-live-"))
    shutil.copytree(ROOT / "examples" / "shop", tmp / "shop", ignore=shutil.ignore_patterns("target"))
    shutil.copytree(ROOT / "examples" / "api", tmp / "shop" / "web")
    real, home = pathlib.Path.home() / ".fenvyr", tmp / "home"
    (home / "models").mkdir(parents=True)
    for m in (real / "models").glob("*coder-1.5b*.gguf"): os.link(m, home / "models" / m.name)
    shutil.copytree(real / "runtime", home / "runtime")
    env = {**os.environ, "FENVYR_NO_BROWSER": "1", "FENVYR_HOME": str(home), "FENVYR_GALLERY": str(tmp / "gallery"), "FENVYR_GPU_LAYERS": "0"}
    p = subprocess.Popen([str(ROOT / "dist" / "fenvyr.exe"), "app", str(tmp / "shop")], stdout=subprocess.PIPE, encoding="utf-8", env=env)
    atexit.register(shutil.rmtree, tmp, True); atexit.register(p.kill)
    url = next(m.group(0) for m in (re.search(r"http://\S+", l) for l in p.stdout) if m)
    log, n, clock = [], 0, 0.0
    with sync_playwright() as w:
        b = w.chromium.launch(); pg = b.new_page(viewport={"width": W, "height": H}, device_scale_factor=1.5, color_scheme="dark")

        def shot(length, **more):
            nonlocal n, clock
            pg.screenshot(path=str(SHOTS / f"{n:04}.jpg"), type="jpeg", quality=92)
            log.append(dict(shot=n, at=clock, **more)); n += 1; clock += length

        def hold(seconds):
            end = clock + seconds
            while clock < end - .01:
                t = time.time(); shot(0); took = min(.2, time.time() - t); nonlocal_add(took)

        def nonlocal_add(s):
            nonlocal clock
            clock += s

        def mouse(where, click=True, travel=.7):
            box = pg.locator(where).first.bounding_box(); x, y = box["x"] + box["width"] * .5, box["y"] + box["height"] * .5
            log.append(dict(at=clock + travel, mouse=[x, y])); hold(travel); pg.mouse.move(x, y); hold(.2)
            if click: log.append(dict(at=clock, click=1)); pg.mouse.click(x, y)

        def camera(x, y, zoom): log.append(dict(at=clock, camera=[x, y, zoom]))

        def write(text):
            for ch in text: pg.keyboard.type(ch); shot(.055)

        def wait():
            nonlocal clock
            first, began = len(log), time.time(); start = clock
            while pg.locator("#stop").is_visible(): shot(0); pg.wait_for_timeout(350)
            frames = log[first:]; long = min(WAIT, max(.8, len(frames) * .12))
            for i, f in enumerate(frames): f["at"] = start + long * i / max(1, len(frames))
            clock = start + long; print(f"waited {time.time() - began:.0f} s, shown in {long:.1f} s", flush=True)

        pg.goto(url); pg.wait_for_selector("text=On this computer")
        pg.click("#access"); pg.click("#ask button.solid"); pg.wait_for_selector("text=Builds allowed"); pg.wait_for_timeout(400)
        log.append(dict(at=0, mouse=[980, 700])); camera(W / 2, H / 2, 1); hold(1.1)
        camera(W * .62, H * .55, 1.28); mouse("#ideas >> text=Find and fix", travel=1); hold(.4); camera(W * .5, H * .4, 1.2); wait()
        camera(W / 2, H / 2, 1); hold(1.9)
        if not pg.locator("#pclose").is_visible(): mouse("text=Review changes"); hold(.4)
        camera(W * .8, H * .32, 1.38); hold(3)
        camera(W / 2, H / 2, 1); hold(.8)
        mouse("#pclose"); hold(.3); mouse("#q"); camera(W * .62, H * .7, 1.25); write("/sightaud"); hold(.6); pg.keyboard.press("Enter"); hold(.3); wait()
        camera(W * .6, H * .45, 1.18); hold(2.4)
        mouse("#log button.f >> nth=0"); camera(W / 2, H / 2, 1); hold(2.6)
        assert "Users" not in pg.locator("body").inner_text(), "a private folder name is in the film"
        b.close()
    p.kill(); p.wait()
    (SHOTS / "log.json").write_text(json.dumps(dict(length=clock, log=log)))
    print(f"{n} pictures, {clock:.1f} s")


def cut():
    d = json.loads((SHOTS / "log.json").read_text()); log, length = d["log"], d["length"]
    shots = sorted((e for e in log if "shot" in e), key=lambda e: e["at"]); mice = [(e["at"], e["mouse"]) for e in log if "mouse" in e]
    cams = [(e["at"], e["camera"]) for e in log if "camera" in e]; clicks = [e["at"] for e in log if "click" in e]
    ease = lambda t: t * t * (3 - 2 * t) if 0 < t < 1 else float(t >= 1)

    def glide(keys, t, span, ends):
        at = list(keys[0][1])
        for when, to in keys[1:]:
            k = ease((t - (when - span if ends else when)) / span); at = [a + (b - a) * k for a, b in zip(at, to)]
        return at
    arrow = [(0, 0), (0, 19), (4.6, 15), (7.8, 22), (11, 20.6), (7.9, 13.8), (14, 13.8)]
    out = ROOT / "site" / "art" / "app-live.mp4"; OW, OH = 1440, 900
    ff = subprocess.Popen(["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{OW}x{OH}", "-r", str(FPS), "-i", "-", "-c:v", "libx264", "-preset", "slow", "-crf", "25", "-pix_fmt", "yuv420p", "-movflags", "+faststart", str(out)], stdin=subprocess.PIPE)
    i, seen, im = 0, -1, None
    for f in range(int(length * FPS)):
        t = f / FPS
        while i + 1 < len(shots) and shots[i + 1]["at"] <= t: i += 1
        if shots[i]["shot"] != seen: seen = shots[i]["shot"]; im = Image.open(SHOTS / f"{seen:04}.jpg").convert("RGB")
        x, y, z = glide(cams, t, 1.0, False); w, h = W / z, H / z
        left, top = min(max(0, x - w / 2), W - w), min(max(0, y - h / 2), H - h)
        o = im.resize((OW, OH), Image.LANCZOS, box=[v * 1.5 for v in (left, top, left + w, top + h)])
        mx, my = glide(mice, t, .7, True); s = OW / w; px, py = (mx - left) * s, (my - top) * s; g = ImageDraw.Draw(o, "RGBA")
        for c in clicks:
            k = (t - c) / .45
            if 0 <= k < 1: r = 8 + 26 * k; g.ellipse((px - r, py - r, px + r, py + r), outline=(255, 255, 255, int(200 * (1 - k))), width=3)
        g.polygon([(px + a * 1.35, py + b * 1.35) for a, b in arrow], fill=(255, 255, 255, 255), outline=(20, 25, 24, 255))
        ff.stdin.write(o.tobytes())
        if f == int(FPS * .5): o.save(ROOT / "site" / "art" / "app-live.webp", quality=84)
    ff.stdin.close(); assert ff.wait() == 0; print(out, out.stat().st_size, f"{length:.1f} s")


if "--cut" not in sys.argv: record()
cut()
