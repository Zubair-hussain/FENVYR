"""Makes the share images, the Kaggle pictures and the covers of the stories: python site/cards.py"""
import pathlib
from playwright.sync_api import sync_playwright

here = pathlib.Path(__file__).parent
BRAND = '<div class="brand"><img src="icon.svg">Fenvyr</div>'
FOX, LAPTOP = '<img class="fox" src="art/fox-880.webp">', '<img class="laptop" src="art/laptop.webp">'
SHARE = f'<div class="dots"></div><div class="share">{FOX}{LAPTOP}{BRAND}<h1>The coding assistant that runs on your own computer</h1><p>Free and open source</p></div>'
WIDE = f'<div class="dots"></div><div class="wide">{FOX}<h1>Small models that repair code on your own computer</h1></div>'
# 24 test programs: 20 repaired, 2 that looked repaired, 2 left alone. See docs/BENCHMARKS.md.
GRID = '<div class="row">' + "<i></i>" * 20 + '<i class="no"></i>' * 2 + '<i class="off"></i>' * 2 + "</div>"
paper = lambda kind, x, y, lean, title, text: f'<div class="paper {kind}" style="left:{x}px;top:{y}px;transform:rotate({lean}deg)"><b>{title}</b>{text}</div>'
COVERS = {
    "shop": f'<div class="cover pale">{paper("", 535, 45, 4, "Fixed", "main.rs:13")}{paper("coral", 520, 350, -4, "Not fixed", "main.rs:30")}{paper("green", 50, 225, -6, "3 of 4 repaired", "proved by cargo")}</div>',
    "eleven-million-lines": '<div class="cover"><div class="big">11,257,815</div><p>lines searched in 1.4 seconds</p></div>',
    "the-audit-stopped-us": f'<div class="cover sand">{paper("", 90, 90, -4, "Text run as a program", "found by sightaud")}{paper("", 480, 320, 5, "Dangerous code in a page script", "found by sightaud")}</div>',
    "compiles-but-wrong": f'<div class="cover">{GRID}<p style="margin-top:36px">24 programs: 20 repaired, 2 wrong, 2 left alone</p></div>',
    "make-a-film": '<div class="strip"><img src="art/lantern.jpg"><img src="art/sky.jpg"><img src="art/home.jpg"><img src="art/sunrise.jpg"></div>',
    "before-you-publish": f'<div class="cover pale">{paper("coral", 70, 80, -4, "Before", "os.system(cmd + folder)")}{paper("green", 490, 330, 4, "After", "subprocess.run([cmd, folder])")}</div>',
    "why-offline": f'<div class="cover blue"><img src="art/trees.webp" style="position:absolute;left:0;bottom:-30px;width:2000px;max-width:none">{paper("", 500, 120, 4, "No internet", "fenvyr docs python loop")}</div>',
}
with sync_playwright() as p:
    page = p.chromium.launch(args=["--allow-file-access-from-files"]).new_page()
    todo = [("share.jpg", 1200, 630, SHARE), ("github-preview.jpg", 1280, 640, SHARE), ("kaggle-thumbnail.jpg", 1120, 560, SHARE), ("kaggle-header.jpg", 1900, 400, WIDE)]
    for name, w, h, html in todo + [(f"art/{k}.jpg", 1200, 630, v) for k, v in COVERS.items()]:
        page.set_viewport_size({"width": w, "height": h})
        page.goto((here / "card.html").as_uri()); page.evaluate("html => { document.body.innerHTML = html }", html)
        page.evaluate("document.fonts.ready"); page.wait_for_load_state("networkidle"); page.wait_for_timeout(200)
        page.screenshot(path=str(here / name), type="jpeg", quality=88)
