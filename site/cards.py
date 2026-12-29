"""Makes the share image and the Kaggle pictures: python site/cards.py"""
import pathlib
from playwright.sync_api import sync_playwright

here = pathlib.Path(__file__).parent
with sync_playwright() as p:
    browser = p.chromium.launch()
    for name, w, h in (("share.jpg", 1200, 630), ("github-preview.jpg", 1280, 640), ("kaggle-thumbnail.jpg", 1120, 560), ("kaggle-header.jpg", 1900, 400)):
        page = browser.new_page(viewport={"width": w, "height": h})
        page.goto((here / "card.html").as_uri()); page.evaluate("document.fonts.ready"); page.wait_for_timeout(300)
        page.screenshot(path=str(here / name), type="jpeg", quality=90)
    browser.close()
