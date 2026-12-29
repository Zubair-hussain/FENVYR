"""Frames of lessons without sound, to check the look: python videos/look.py OUT.png LESSON SCENE [LESSON SCENE ...]"""
import subprocess, sys, tempfile
from playwright.sync_api import sync_playwright
import make
with sync_playwright() as p, tempfile.TemporaryDirectory() as d:
    b = p.chromium.launch(); pg = b.new_page(viewport={"width": 1920, "height": 1080}); pairs = list(zip(sys.argv[2::2], sys.argv[3::2]))
    pg.on("pageerror", lambda e: print("ERROR", e))
    for i, (l, k) in enumerate(pairs):
        scenes = make.lessons()[int(l)][1]
        for n, s in enumerate(scenes): s.update(start=n * 10, end=n * 10 + 10, caps=[{"text": s["say"][:88], "end": 10}])
        pg.goto((make.HERE / "stage.html").as_uri()); pg.evaluate("v => { V = v }", scenes)
        t = float(k); pg.evaluate("t => { seek(t) }", t * 10 if t % 1 else t * 10 + 9.9); pg.wait_for_timeout(250); pg.screenshot(path=f"{d}/{i:02d}.png")
        w = pg.evaluate("(() => { const e = document.querySelector('.w') || document.querySelector('.p') || document.querySelector('.t') || document.querySelector('.i'); return [e.scrollHeight - e.clientHeight, e.scrollWidth - e.clientWidth] })()")
        if max(w) > 1: print("too big", l, k, w)
    b.close()
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", f"{d}/%02d.png", "-vf", f"scale=800:-1,tile=3x{-(-len(pairs) // 3)}:padding=6", "-frames:v", "1", sys.argv[1]], check=True)
