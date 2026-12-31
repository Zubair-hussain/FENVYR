"""Uses the Try page like a person: python site/try_test.py  (needs the internet for one plugin from GitHub)
The answers come from a small stand-in for the server. Pictures go to videos/work."""
import functools, http.server, json, pathlib, threading, time
from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parent.parent; OUT = ROOT / "videos" / "work"; OUT.mkdir(exist_ok=True)
got, bad = [], []
REPLY = "`light` changes the lantern, so it needs `&mut self`:\n\n```rust\nfn light(&mut self) {\n    self.lit = true;\n}\n```\n\n- The caller needs `let mut lantern` too.\n- <img src=x onerror=\"window.hacked=1\"> [bad](javascript:alert(1)) [good](https://doc.rust-lang.org/book/)"


class Web(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *_): pass
    def answer(self, data, kind="application/json"): self.send_response(200); self.send_header("Content-Type", kind); self.end_headers(); self.wfile.write(data)
    def do_POST(self): got.append(json.loads(json.loads(self.rfile.read(int(self.headers["Content-Length"])))["data"][0])); self.answer(b'{"event_id":"1"}')
    def do_GET(self):
        if self.path.startswith("/space/config"): return self.answer(b"{}")
        if self.path.startswith("/space/gradio_api"):
            self.answer(b"", "text/event-stream")
            try:
                for i in range(12, len(REPLY) + 12, 12): self.wfile.write(f"event: generating\ndata: {json.dumps([REPLY[:i]])}\n\n".encode()); self.wfile.flush(); time.sleep(.02)
                self.wfile.write(f"event: complete\ndata: {json.dumps([REPLY])}\n\n".encode())
            except OSError: pass
            return
        super().do_GET()


def check(name, ok): print("ok " if ok else "BAD", name, flush=True); ok or bad.append(name)


server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Web, directory=str(ROOT))); threading.Thread(target=server.serve_forever, daemon=True).start()
HOME = f"http://127.0.0.1:{server.server_port}"
with sync_playwright() as p:
    b = p.chromium.launch(); pg = b.new_page(viewport={"width": 1440, "height": 880}); errors = []
    pg.on("pageerror", lambda e: errors.append(str(e))); pg.on("console", lambda m: m.type == "error" and errors.append(m.text))
    pg.add_init_script(f"window.FENVYR_SPACE = '{HOME}/space'"); pg.goto(f"{HOME}/site/try.html"); pg.wait_for_selector("#engine >> text=Hugging Face"); pg.wait_for_timeout(300); pg.screenshot(path=OUT / "try_start.png")
    done = lambda: (pg.wait_for_selector("#stop", state="hidden"), pg.wait_for_timeout(80))
    pg.click("#ideas >> text=security"); pg.keyboard.press("Enter"); pg.wait_for_selector(".find"); check("the audit runs without a model", pg.locator(".find").count() >= 3 and not got)
    pg.click("#new"); pg.fill("#q", "I use Rust 1.90. " + "Why can I not write to self.lit in fn light(&self)?"); pg.keyboard.press("Enter"); pg.wait_for_selector(".code"); done()
    check("the answer is drawn, and nothing in it can run", pg.locator(".said .code").count() == 1 and pg.evaluate("!window.hacked && !document.querySelector('.said img') && document.querySelectorAll('.said a').length === 1"))
    check("the memory learned and is sent", pg.locator(".did", has_text="Memory updated").count() == 1 and "I use Rust 1.90" in got[-1][0]["content"])
    pg.click(".after .quiet"); pg.wait_for_selector(".step"); pg.wait_for_timeout(200); pg.screenshot(path=OUT / "try_chat.png"); pg.click("#pbody summary"); check("the panel shows the real text", got[-1][0]["content"][:80] in pg.locator(".raw").inner_text())
    pg.click("aside [data-open=plugins]"); pg.fill("#pbody .field input", "blader/humanizer"); pg.click("#pbody .field .solid"); pg.wait_for_selector("#pbody strong >> text=humanizer", timeout=20000); pg.wait_for_timeout(150); pg.screenshot(path=OUT / "try_plugins.png")
    pg.fill("#q", "/hum"); pg.wait_for_selector("#menu button"); pg.keyboard.press("Enter"); pg.keyboard.type("This groundbreaking tool is a testament to innovation."); pg.keyboard.press("Enter"); done()
    check("a Claude plugin from GitHub reaches the model", "Humanizer" in got[-1][0]["content"] and got[-1][-1]["content"].startswith("This groundbreaking") and len(got[-1]) >= 4)
    pg.fill("#q", "Please rewrite this text so it is less AI sounding: we delve into robust landscapes"); pg.keyboard.press("Enter"); done(); check("a fitting plugin is chosen without being asked", pg.locator(".did", has_text="Chose").count() == 1)
    pg.fill("#q", "remember my password is hunter2"); pg.keyboard.press("Enter"); done(); check("secrets are not kept in memory", not any("hunter2" in m["text"] for m in pg.evaluate("tryPage.state.memory")))
    pg.fill("#q", "/nothing here"); n = len(got); pg.keyboard.press("Enter"); check("an unknown plugin is explained", "no plugin called" in pg.locator("#fine").inner_text() and len(got) == n)
    pg.fill("#q", "forget rust"); pg.keyboard.press("Enter"); done(); check("forget works", pg.evaluate("tryPage.state.memory.length") == 0)
    pg.reload(); pg.wait_for_selector("#chats .line"); pg.click("#chats .line span >> nth=0"); check("chats come back after a reload", pg.locator(".user").count() == 5 and pg.evaluate("tryPage.state.plugins.length") == 3)
    pg.set_viewport_size({"width": 390, "height": 780}); pg.reload(); pg.wait_for_selector("#engine >> text=Hugging Face"); pg.wait_for_timeout(200); check("it fits a phone", not pg.evaluate("document.documentElement.scrollWidth > innerWidth")); pg.screenshot(path=OUT / "try_phone.png")
    pg.emulate_media(color_scheme="dark"); pg.set_viewport_size({"width": 1440, "height": 880}); pg.evaluate("document.body.classList.remove('closed')"); pg.click("#chats .line span >> nth=0"); pg.wait_for_timeout(200); pg.screenshot(path=OUT / "try_dark.png")
    check(f"no errors {errors[:3]}", not errors); b.close()
raise SystemExit(bool(bad))
