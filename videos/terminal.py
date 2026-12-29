"""Records the real terminal interface and draws its screens.
Usage: python videos/terminal.py OUT.png PROJECT COLSxROWS "text" ["text" ...]"""
import html, json, os, pathlib, re, subprocess, sys, tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent


def record(project, size, typed, out, engine=None, show="C:\\code\\shop"):
    env = {**os.environ, "FENVYR_RECORD": str(out), "FENVYR_ROOT": str(project), "FENVYR_SIZE": size, "FENVYR_TYPE": "\n".join(typed), "FENVYR_SHOW": show,
           "FENVYR_ENGINE": str(engine or ROOT / "dist" / "fenvyr-engine.exe")}
    r = subprocess.run(["go", "test", "./internal/tui", "-run", "TestRecord", "-count=1", "-timeout", "60m"], cwd=ROOT / "ui", env=env, capture_output=True, encoding="utf-8")
    if r.returncode:
        raise SystemExit(r.stdout + r.stderr)
    return json.loads(pathlib.Path(out).read_text(encoding="utf-8"))


def to_html(screen):
    """Turns terminal colours into spans."""
    out, style = [], {}
    for part in re.split(r"(\x1b\[[0-9;]*m)", screen):
        m = re.fullmatch(r"\x1b\[([0-9;]*)m", part)
        if not m:
            if part:
                text = html.escape(part)
                css = ";".join(f"{k}:{v}" for k, v in style.items() if k != "swap")
                if style.get("swap"):
                    css = "color:#181818;background:#d8d8d8"
                out.append(f'<span style="{css}">{text}</span>' if css else text)
            continue
        n = [int(x or 0) for x in m[1].split(";")]
        i = 0
        while i < len(n):
            if n[i] == 0: style = {}
            elif n[i] == 1: style["font-weight"] = "700"
            elif n[i] == 7: style["swap"] = 1
            elif n[i] == 27: style.pop("swap", None)
            elif n[i] in (38, 48) and n[i + 1] == 2:
                style["color" if n[i] == 38 else "background"] = "#%02x%02x%02x" % tuple(n[i + 2:i + 5]); i += 4
            elif n[i] in (38, 48) and n[i + 1] == 5:
                g = n[i + 2]; style["color" if n[i] == 38 else "background"] = "#8c8c8c" if g >= 8 else "#d8d8d8"; i += 2
            i += 1
    return "".join(out)


STYLE = "<style>body{margin:0;background:#181818;color:#e6e6e6}pre{margin:0;padding:18px 20px;font:16px/1.25 'Cascadia Mono','Cascadia Code',Consolas,monospace;font-variant-ligatures:none;display:inline-block}</style>"

if __name__ == "__main__":
    from playwright.sync_api import sync_playwright
    out, project, size, *typed = sys.argv[1:]
    frames = record(project, size, typed, pathlib.Path(tempfile.gettempdir()) / "fenvyr-screens.json", os.environ.get("FENVYR_ENGINE"))
    with sync_playwright() as w:
        b = w.chromium.launch()
        pg = b.new_page(viewport={"width": 1600, "height": 1200}, device_scale_factor=1.4)
        pg.set_content(STYLE + "<pre>" + to_html(frames[-1]["screen"]) + "</pre>")
        pg.locator("pre").screenshot(path=out)
        b.close()
    print(len(frames), "screens,", round(frames[-1]["at"], 1), "seconds")
