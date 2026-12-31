"""Uses every control of the landing page in a real browser: python site/test.py"""
import functools
import http.server
import pathlib
import sys
import threading
from urllib.parse import parse_qs, unquote, urlsplit
from playwright.sync_api import sync_playwright

ICONS = "[...document.querySelectorAll('link[rel=icon], link[rel=apple-touch-icon], link[rel=manifest]')].map(l => l.href)"
FACTS = "JSON.parse(document.querySelector('script[type=\"application/ld+json\"]').textContent)['@graph'].map(x => x['@type'])"
here, bad = pathlib.Path(__file__).resolve().parent, []


class Server(http.server.ThreadingHTTPServer):
    request_queue_size = 128


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *_): pass


server = Server(("127.0.0.1", 0), functools.partial(Quiet, directory=str(here.parent))); threading.Thread(target=server.serve_forever, daemon=True).start()
HOME = f"http://127.0.0.1:{server.server_port}/site/"


def check(name, ok, seen=""):
    print("ok   " if ok else "WRONG", name, "" if ok else seen)
    if not ok: bad.append(name)


with sync_playwright() as p:
    browser = p.chromium.launch(args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"])
    page = browser.new_page(viewport={"width": 1440, "height": 810}); errors = []
    page.on("pageerror", lambda e: errors.append(str(e))); page.on("requestfailed", lambda r: "ABORTED" in (r.failure or "") or errors.append(r.url))
    page.add_init_script("window.opened=[]; window.open=(u)=>{opened.push(u)}; Object.defineProperty(navigator,'clipboard',{value:{writeText:async t=>{window.copied=t}}})")
    page.goto(HOME + "index.html"); page.add_style_tag(content="html{scroll-behavior:auto!important}")
    page.wait_for_function("window.motion && motion.things.find(o => o.kind === 'laptop').ready", timeout=30000)
    check("six objects are there in 3D", page.evaluate("motion.things.length") == 6)
    box = page.locator("[data-object=laptop]").bounding_box(); x, y = box["x"] + box["width"] / 2, box["y"] + box["height"] / 2
    page.mouse.move(x, y); page.mouse.down(); page.mouse.move(x + 160, y, steps=4); check("an object can be turned by hand", page.evaluate("motion.things[0].held && motion.things[0].spin > 1")); page.mouse.up()
    page.click("[data-intro] >> nth=0"); page.wait_for_timeout(600); check("the intro plays", page.evaluate("cinema.open && player.src.includes('intro') && !player.paused")); page.click("#shut")
    check("no personal name in the install lines", not any("hussain" in t.lower() for t in page.locator(".line code").all_inner_texts()))
    for i in (0, 1):
        page.locator("[data-play]").nth(i).scroll_into_view_if_needed(); page.wait_for_function(f"(v => v.currentTime > .2 && !v.paused)(document.querySelectorAll('[data-play]')[{i}])", timeout=15000)
    check("both films play when they are seen", True)
    check("eleven videos are shown", page.locator("[data-film] img").count() == 11)
    page.click("[data-film] >> nth=9"); page.wait_for_timeout(700)
    check("a video plays", page.evaluate("cinema.open && player.src.includes('10-pictures') && !player.paused && player.videoWidth === 1920"), page.evaluate("[player.src, player.paused, player.videoWidth]"))
    page.click("#next"); check("the next video follows", "11-how" in page.evaluate("player.src")); page.click("#shut"); check("the player closes", not page.evaluate("cinema.open"))
    page.locator("#compare input").fill("20"); check("before and after can be compared", page.evaluate("compare.style.getPropertyValue('--cut-at')") == "20%")
    page.evaluate("player.pause()")
    for lang, n in (("javascript", 3), ("c", 3), ("python", 4)):
        page.click(f"[data-sample={lang}]"); check(f"the audit finds problems in {lang}", page.locator("#found li").count() >= n, page.locator("#found li").count())
    page.fill("#code", "print('hello')\n"); page.wait_for_timeout(350); check("clean code has no findings", page.inner_text("#count").startswith("Nothing"))
    for system, word in (("mac", "macos-arm64.tar.gz"), ("linux", "linux-x64.tar.gz"), ("npm", "fenvyr-npm.tgz"), ("windows", "windows-x64.zip")):
        page.click(f"[data-system={system}]"); check(f"the {system} file is offered", word in page.locator("#files a").first.get_attribute("href"))
    check("every install line can be copied", page.locator("[data-copy]").count() == 5)
    page.click("#copy"); check("the install line is copied", "install.ps1" in (page.evaluate("window.copied") or ""))
    page.fill("#report [name=title]", "It stops & waits"); page.fill("#report [name=text]", "Line one\nLine two"); page.click("#report button")
    page.check("#report [value=idea]"); page.click("#report button"); page.fill("#comment textarea", "Great work"); page.click("#comment button")
    urls = page.evaluate("opened"); q = [parse_qs(urlsplit(u).query) for u in urls]
    check("a problem becomes an issue", "/issues/new" in urls[0] and q[0]["template"] == ["problem.yml"] and q[0]["what"] == ["Line one\nLine two"] and q[0]["title"] == ["It stops & waits"], urls[0])
    check("an idea becomes an issue", q[1]["template"] == ["idea.yml"] and "wish" in q[1], urls[1])
    check("a comment becomes a discussion", "/discussions/new" in urls[2] and q[2]["body"] == ["Great work"], urls[2])
    check("every picture has a text or is marked as decoration, and a size", page.evaluate("[...document.images].every(i => i.hasAttribute('alt') && i.width && i.getAttribute('height'))"))
    check("nothing failed to load", not errors, errors)
    for size in ((390, 844), (820, 1180), (1920, 1080)):
        page.set_viewport_size({"width": size[0], "height": size[1]}); check(f"no sideways scrolling at {size[0]}", page.evaluate("document.documentElement.scrollWidth <= innerWidth"))
    page.evaluate("document.querySelectorAll('img').forEach(i => i.loading = 'eager')"); page.wait_for_timeout(500)
    check("every picture is there", page.evaluate("[...document.images].filter(i => !i.naturalWidth).map(i => i.src)") == [], page.evaluate("[...document.images].filter(i => !i.naturalWidth).map(i => i.src)"))
    there = lambda l: (here.parent / unquote(urlsplit(l).path).lstrip("/")).exists()
    icons = page.evaluate(ICONS); check("the tab and phone icons are there", len(icons) == 4 and all(map(there, icons)), icons)
    check("the front page has a clear title for search engines", page.locator("h1").count() == 1 and "coding assistant" in page.locator("h1").inner_text() and page.evaluate(FACTS) == ["WebSite", "SoftwareApplication"] + ["VideoObject"] * 12 + ["FAQPage"], page.evaluate(FACTS))
    names = page.evaluate("[...document.querySelectorAll('a.card')].map(a => a.getAttribute('href'))"); check("three case studies and four articles", len(names) == 7, names)
    for name in names:
        page.goto(HOME + name); page.evaluate("document.querySelectorAll('img').forEach(i => i.loading = 'eager')"); page.wait_for_timeout(150)
        links = page.evaluate("[...document.querySelectorAll('a[href]')].map(a => a.href).filter(h => h.startsWith(location.origin))")
        gone = [l for l in links + page.evaluate(ICONS) if not there(l)] + page.evaluate("[...document.images].filter(i => !i.naturalWidth).map(i => i.src)")
        check(f"{name} reads well", page.locator("article p").count() >= 5 and len(page.evaluate(ICONS)) == 4 and page.evaluate(FACTS) == ["Article", "BreadcrumbList"] and not gone, gone)
    plain = browser.new_context(java_script_enabled=False).new_page(); plain.goto(HOME + "index.html")
    check("the page also shows without scripts", all(plain.locator(q).count() == n and plain.locator(q).first.is_visible() for q, n in ((".film-card", 11), ("a.card", 7), (".slip", 4), (".faq div", 9), (".hero .fox", 1), ("#report", 1))))
    browser.close()
sys.exit(1 if bad else 0)
