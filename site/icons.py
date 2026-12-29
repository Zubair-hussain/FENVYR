"""Makes the tab and phone icons from icon.svg: python site/icons.py"""
import io
import pathlib
from PIL import Image
from playwright.sync_api import sync_playwright

here = pathlib.Path(__file__).parent
svg = (here / "icon.svg").read_text(encoding="utf-8")
with sync_playwright() as p:
    browser = p.chromium.launch()

    def draw(size, fox=1.0, back="transparent"):
        page = browser.new_page(viewport={"width": size, "height": size})
        page.set_content(f"<style>body{{margin:0;height:100vh;display:grid;place-items:center;background:{back}}}svg{{width:{fox * 100}vw}}</style>{svg}")
        picture = Image.open(io.BytesIO(page.screenshot(omit_background=True))); page.close()
        return picture

    tab = [draw(n) for n in (48, 32, 16)]
    tab[0].save(here / "favicon.ico", sizes=[t.size for t in tab], append_images=tab[1:])
    # Phones cut the corners themselves, so these fill the whole square.
    for name, size in (("apple-touch-icon.png", 180), ("icon-192.png", 192), ("icon-512.png", 512)):
        draw(size, .62, "#2f0805").convert("RGB").save(here / name, optimize=True)
    browser.close()
