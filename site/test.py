"""Uses every control of the landing page in a real browser: python site/test.py"""
import pathlib
import sys
from urllib.parse import parse_qs, unquote, urlsplit
from playwright.sync_api import sync_playwright

ICONS = "[...document.querySelectorAll('link[rel=icon], link[rel=apple-touch-icon], link[rel=manifest]')].map(l => l.href)"
FACTS = "JSON.parse(document.querySelector('script[type=\"application/ld+json\"]').textContent)['@graph'].map(x => x['@type'])"
here, bad = pathlib.Path(__file__).parent, []


def check(name, ok, seen=""):
    print("ok   " if ok else "WRONG", name, "" if ok else seen)
    if not ok: bad.append(name)


with sync_playwright() as p:
    browser = p.chromium.launch(args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"])
    page = browser.new_page(viewport={"width": 1440, "height": 810}); errors = []
    page.on("pageerror", lambda e: errors.append(str(e))); page.on("requestfailed", lambda r: "ABORTED" in (r.failure or "") or errors.append(r.url))
    page.add_init_script("window.opened=[]; window.open=(u)=>{opened.push(u)}; Object.defineProperty(navigator,'clipboard',{value:{writeText:async t=>{window.copied=t}}})")
    page.goto((here / "index.html").as_uri()); page.add_style_tag(content="html{scroll-behavior:auto!important}")
    page.click("#sound"); page.wait_for_timeout(400)
    check("the intro plays with sound", page.evaluate("!intro.muted && !intro.paused"))
    for toy, word in (("fix", "/fix"), ("video", "/video"), ("offline", "/docs"), ("fox", "fenvyr")):
        page.click(f"[data-toy={toy}]"); check(f"the object {toy} explains itself", word in page.inner_text("#tell-code"))
    box = page.locator("#toys").bounding_box(); before = page.locator("#toys").screenshot()
    x, y = box["x"] + box["width"] * .21, box["y"] + box["height"] * .18; page.mouse.move(x, y); page.mouse.down()
    held = page.evaluate("toys.classList.contains('holding')"); page.mouse.move(x + 260, y + 160, steps=5); page.mouse.up(); page.wait_for_timeout(250)
    check("an object can be held and thrown", held and page.locator("#toys").screenshot() != before)
    check("eleven videos are shown", page.locator("[data-film] img").count() == 11)
    page.click("[data-film] >> nth=9"); page.wait_for_timeout(700)
    check("a video plays", page.evaluate("cinema.open && player.src.includes('10-pictures') && !player.paused && player.videoWidth === 1920"), page.evaluate("[player.src, player.paused, player.videoWidth]"))
    page.click("#next"); check("the next video follows", "11-how" in page.evaluate("player.src")); page.click("#shut"); check("the player closes", not page.evaluate("cinema.open"))
    page.locator("#compare input").fill("20"); check("before and after can be compared", page.evaluate("compare.style.getPropertyValue('--cut')") == "20%")
    page.evaluate("player.pause()")
    for lang, n in (("javascript", 3), ("c", 3), ("python", 4)):
        page.click(f"[data-sample={lang}]"); check(f"the audit finds problems in {lang}", page.locator("#found li").count() >= n, page.locator("#found li").count())
    page.fill("#code", "print('hello')\n"); page.wait_for_timeout(350); check("clean code has no findings", page.inner_text("#count").startswith("Nothing"))
    for system, word in (("mac", "macos-arm64.tar.gz"), ("linux", "linux-x64.tar.gz"), ("npm", "fenvyr-npm.tgz"), ("windows", "windows-x64.zip")):
        page.click(f"[data-system={system}]"); check(f"the {system} file is offered", word in page.locator("#files a").first.get_attribute("href"))
    page.click("#copy"); check("the install line is copied", "install.ps1" in (page.evaluate("window.copied") or ""))
    page.fill("#report [name=title]", "It stops & waits"); page.fill("#report [name=text]", "Line one\nLine two"); page.click("#report button")
    page.check("#report [value=idea]"); page.click("#report button"); page.fill("#comment textarea", "Great work"); page.click("#comment button")
    urls = page.evaluate("opened"); q = [parse_qs(urlsplit(u).query) for u in urls]
    check("a problem becomes an issue", "/issues/new" in urls[0] and q[0]["template"] == ["problem.yml"] and q[0]["what"] == ["Line one\nLine two"] and q[0]["title"] == ["It stops & waits"], urls[0])
    check("an idea becomes an issue", q[1]["template"] == ["idea.yml"] and "wish" in q[1], urls[1])
    check("a comment becomes a discussion", "/discussions/new" in urls[2] and q[2]["body"] == ["Great work"], urls[2])
    check("nothing failed to load", not errors, errors)
    for size in ((390, 844), (820, 1180), (1920, 1080)):
        page.set_viewport_size({"width": size[0], "height": size[1]}); check(f"no sideways scrolling at {size[0]}", page.evaluate("document.documentElement.scrollWidth <= innerWidth"))
    page.evaluate("document.querySelectorAll('img').forEach(i => i.loading = 'eager')"); page.wait_for_timeout(500)
    check("every picture is there", page.evaluate("[...document.images].filter(i => !i.naturalWidth).map(i => i.src)") == [], page.evaluate("[...document.images].filter(i => !i.naturalWidth).map(i => i.src)"))
    there = lambda l: pathlib.Path(unquote(urlsplit(l).path).lstrip("/")).exists()
    icons = page.evaluate(ICONS); check("the tab and phone icons are there", len(icons) == 4 and all(map(there, icons)), icons)
    check("the front page has a clear title for search engines", page.locator("h1").inner_text().split() == ["Meet", "Fenvyr"] and page.evaluate(FACTS) == ["SoftwareApplication"] + ["VideoObject"] * 12, page.evaluate(FACTS))
    names = page.evaluate("[...document.querySelectorAll('.case, .post')].map(a => a.getAttribute('href'))"); check("three case studies and four articles", len(names) == 7, names)
    for name in names:
        page.goto((here / name).as_uri()); page.evaluate("document.querySelectorAll('img').forEach(i => i.loading = 'eager')"); page.wait_for_timeout(150)
        links = page.evaluate("[...document.querySelectorAll('a[href]')].map(a => a.href).filter(h => h.startsWith('file:'))")
        gone = [l for l in links + page.evaluate(ICONS) if not there(l)] + page.evaluate("[...document.images].filter(i => !i.naturalWidth).map(i => i.src)")
        check(f"{name} reads well", page.locator("article p").count() >= 5 and len(page.evaluate(ICONS)) == 4 and page.evaluate(FACTS) == ["Article", "BreadcrumbList"] and not gone, gone)
    plain = browser.new_context(java_script_enabled=False).new_page(); plain.goto((here / "index.html").as_uri())
    check("the page also shows without scripts", all(plain.locator(q).count() == n and plain.locator(q).first.is_visible() for q, n in ((".film-card", 11), (".case", 3), (".post", 4), (".feat", 3), ("#report", 1))))
    browser.close()
sys.exit(1 if bad else 0)
