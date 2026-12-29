"""Makes the tutorial videos: python videos/make.py [NUMBER ...]

Needs: pip install kokoro-onnx soundfile playwright, ffmpeg on PATH, and
KOKORO_DIR pointing at the folder with the Kokoro model files. Run capture.py,
shots.py and studio.py first. The voice is computer generated (Kokoro, Apache-2.0).
"""
import json, os, pathlib, re, subprocess, sys, textwrap
from concurrent.futures import ProcessPoolExecutor

HERE = pathlib.Path(__file__).resolve().parent
WORK = HERE / "work"
FPS = 30
VOICE = "am_michael"


def lessons():
    c = json.loads((WORK / "captures.json").read_text(encoding="utf-8"))
    b = {k: json.loads((HERE.parent / "bench" / "results" / f"heldout-{k}.json").read_text(encoding="utf-8"))["summary"] for k in ("1.5b-chain", "1.5b-patch-only", "0.5b-chain")}
    full = b["1.5b-chain"]
    n = full["tasks"]

    def part(key, start=None, count=18, stop=None):
        ls = c[key]
        i = next((k for k, l in enumerate(ls) if start in l), 0) if start else 0
        ls = ls[i:]
        if stop:
            j = next((k for k, l in enumerate(ls) if k and stop in l), len(ls))
            ls = ls[:j]
        return [l for l in ls[:count]]

    wrap = lambda ls: [w for l in ls for w in (textwrap.wrap(l, 90, subsequent_indent=" " * (len(l) - len(l.lstrip()))) or [""])]
    title = lambda k, t, s, say: dict(type="title", kicker=f"Fenvyr   ·   Lesson {k} of 11", title=t, sub=s, say=say)
    term = lambda cmd, lines, say: dict(type="term", cmd=cmd, lines=lines, say=say)
    pts = lambda say, *p: dict(type="points", points=p, say=say)
    img = lambda f, say: dict(type="image", src=f"work/app_{f}.png", say=say)
    done = lambda say: dict(type="title", kicker="Fenvyr", title="Free, open source, on your computer", sub="MIT license", say=say)
    files, lines, _, secs = re.match(r"(\d+) files, (\d+) lines, (\d+) symbols.* in ([\d.]+)s", c["big_index"][0]).groups()
    fixed = re.match(r"(\d+) of (\d+) fixed", c["fix_all"][-1]).groups()
    run_fixed = re.match(r"(\d+) of (\d+) fixed", c["fix_run"][-1]).groups()
    assert run_fixed[0] == run_fixed[1], "lesson 5 shows a repair that works; record it again"

    return {
        1: ("what-it-is", [
            title(1, "Meet Fenvyr", "An assistant that stays on your computer", "This is Fenvyr. It fixes code, draws pictures and makes short videos, with models that run on your own computer. Let's start with code."),
            term("fenvyr errors", part("errors", count=18), "It reads your project and runs the real compiler. Here it found four errors in a small Rust shop."),
            term("fenvyr fix --all", part("fix_all", count=11), "Then it repairs them. Every change is checked before it is kept, and you see exactly what changed."),
            pts("Three things matter. It is free. It works without the internet. And it tells you when it could not fix something.", ("Free and open source", "MIT license"), ("Works offline", "Your code is not sent to a cloud service"), ("Honest", "It says what it checked, and what it could not fix")),
            done("In the next lesson, we set it up.")]),
        2: ("set-up", [
            title(2, "Set it up", "Windows, Mac and Linux", "Setting up takes one command, on Windows, Mac or Linux. You need about two gigabytes of disk space."),
            dict(type="term", cmd="irm https://raw.githubusercontent.com/Zubair-hussain/fenvyr/main/install.ps1 | iex", lines=c["install"], say="On Windows, open PowerShell and paste this line from the GitHub page. It installs the program, and then downloads the model for code. Each file is checked against a known fingerprint, so a damaged file is refused."),
            dict(type="term", cmd="curl -fsSL https://raw.githubusercontent.com/Zubair-hussain/fenvyr/main/install.sh | sh", lines=c["install_sh"], say="On a Mac or on Linux, open the terminal and paste the other line. It does the same, and never asks for your password."),
            pts("For pictures and videos too, run the setup once more with Create. That needs five more gigabytes.", ("setup.ps1 -Create", "On Windows"), ("setup.sh --create", "On a Mac or Linux")),
            term("fenvyr index", part("index"), "Then go to your project and start. It reads the project once, and after that only reads the files you change."),
            done("From now on, you can switch the internet off.")]),
        3: ("find-errors", [
            title(3, "Find errors", "/errors", "Let's find the errors in a project."),
            term("fenvyr errors", part("untrusted"), "The first time, it reports no errors. But look closer. It tells you that cargo did not run, because this folder is not trusted yet."),
            pts("Why ask? Because building a project can run code that belongs to that project. So you decide.", ("A build can run the project's own code",), ("So Fenvyr asks before the first build",), ("Trust only projects you know",)),
            term("fenvyr trust", part("trust"), "If you know the project, trust it."),
            term("fenvyr errors", part("errors", count=18), "Now the full compiler runs, and here are the four errors. Each one has its place, the line of code, and a hint."),
            done("Next, we fix them.")]),
        4: ("fix-errors", [
            title(4, "Fix errors", "/fix and /undo", "One command repairs the whole project."),
            term("fenvyr fix --all", part("fix_all", count=11), "The first error needed no model at all. The compiler knew the answer, so Fenvyr used it, and checked again."),
            term("fenvyr fix --all", part("fix_all", start="FIXED src/main.rs:17", stop="FIXED src/main.rs:18"), "The second one needed the model. The change is shown line by line, with what proved it."),
            term("fenvyr fix --all", part("fix_all", start="NOT FIXED") if fixed[0] != fixed[1] else part("fix_all")[-8:], f"In total it fixed {fixed[0]} of {fixed[1]}. The last one needs two changes that belong together. The small model could not do it, so Fenvyr says so, and leaves your code alone."),
            term("fenvyr undo", part("undo"), "Changed your mind? Undo takes back the newest fix."),
            done("Always read a fix before you keep it. Code that compiles can still be wrong.")]),
        5: ("three-methods", [
            title(5, "When one method fails, try the next", "/fix run", "Some code runs, but gives the wrong answer. A compiler cannot see that. A test can."),
            term("node price.test.js", c["test_before"], "This test fails. The price list has two bugs."),
            pts("Fenvyr has three ways to ask the model. If one does not work, it moves on to the next.", ("Patch", "Only the lines around the error"), ("Context", "The whole function, related code, and offline documentation"), ("Loop", "Explain the cause, try, read why it failed, try again")),
            term('fenvyr fix --run "node price.test.js"', part("fix_run", stop="FIXED price.js:9"), "The loop went one step too far. After the change, the failure moved on, so that bug is gone. " + ("The model also added a question mark that is not needed. That is why you read each change." if any(l.startswith("+") and "?." in l for l in c["fix_run"]) else "The first method was enough here.")),
            term('fenvyr fix --run "node price.test.js"', part("fix_run", start="FIXED price.js:9"), "Then it went on to the second bug. The price was never rounded to two decimals, because the call was missing."),
            term("node price.test.js", c["test_after"], "And the test passes."),
            done("If the test never passes, every change is taken back.")]),
        6: ("audit", [
            title(6, "Check security with /sightaud", "56 rules, no model, no internet", "/sightaud is a plugin that comes with Fenvyr. It looks for security problems and risky code."),
            term("fenvyr sightaud", part("audit", count=14), "In this small server it found SQL built by joining text, a shell command built from a variable, and a token made with Math.random."),
            pts("You can also use it in scripts, and with GitHub code scanning.", ("fenvyr sightaud --format md", "A report to share"), ("fenvyr sightaud --format sarif", "For GitHub code scanning"), ("fenvyr sightaud --fail-on high", "Stops a release that has serious findings"), ("fenvyr plugin add FOLDER", "Add a plugin of your own")),
            done("The audit shows you where to look. A clean result does not prove that a project is safe.")]),
        7: ("millions-of-lines", [
            title(7, "Millions of lines", "Search a huge project", "How does it handle a really big project?"),
            term("fenvyr index", part("big_index"), f"This test project has more than {int(lines) // 1000000} million lines, in more than {int(files) // 1000 * 1000:,} files. It is made of copies of the Go source code."),
            pts("The first read took about seven seconds when Windows had already seen the files. With brand new files it had not finished after a hundred and ten seconds, because Windows checks each one for viruses. After that, only changed files are read.", ("First read: 7 seconds", "Over 110 seconds if the files are brand new to Windows"), ("Next time: 1.4 seconds", "Only changed files are read"), ("Full audit: 5 seconds", "Core i7-7700HQ laptop, 16 GB memory")),
            term("fenvyr find ReadMIMEHeader", part("big_search"), "Exact search takes about one and a half seconds. The index rules out files that cannot match, and the rest are read from the disk."),
            done("Search by meaning with slash search, by exact text with slash find, and by name with slash symbol.")]),
        8: ("explain", [
            title(8, "Understand an error", "/explain and /docs", "Paste an error, or point to a line, and ask what it means."),
            term("fenvyr explain src/main.rs:13", wrap(part("explain")), "You get the line itself, then a short answer from the model. The model's part is marked, because it can be wrong."),
            term("fenvyr docs E0382", wrap(part("docs", count=15)), "The documentation comes from your computer, not the internet. There is a built in guide, the Rust compiler's own manual, and Go's documentation."),
            pts("You can add your own.", ("fenvyr docs --add C:\\docs\\react", "Any folder with Markdown or text files")),
            done("No internet search, and no guessing where an answer came from.")]),
        9: ("app-window", [
            title(9, "Prefer a window?", "fenvyr app", "Everything also works in an app window."),
            img("start", "Start it with fenvyr app. Your projects and past chats are on the left. Type in the middle, just as you would in any chat."),
            img("menu", "Type a slash to see every command."),
            img("fix", "When it repairs code, the changes open on the right, line by line, with what proved them."),
            img("audit", "The audit lists what it found, and how to fix it."),
            img("plugins", "And plugins can be switched on or off here."),
            done("The window can only be opened from your own computer, with the key in its link.")]),
        10: ("pictures-and-videos", [
            title(10, "Pictures and videos", "/image, /edit and /video", "Fenvyr is not only for code. It can draw a picture, change it, and make a short video."),
            img("image", "Describe what you want, and add 4K for a large picture. This one was drawn on a laptop with a small graphics card, so it took a few minutes."),
            img("edit", "Then say what to change. The fox and the lantern stay the same. Only the light is different."),
            img("film", "For a video, the chat model writes the scenes, and the picture model draws them. You can also use pictures you already have. This video was made that way, in 22 seconds."),
            img("gallery", "Everything you make is saved on your computer, and you can find it here."),
            pts("Two honest limits. A 4K picture is drawn smaller, and then enlarged. And the videos are moving pictures. The fox does not walk.", ("4K is enlarged", "Clean and sharp, but with no extra detail"), ("Videos are moving pictures", "Camera moves, captions and music"), ("Setup with Create", "Gets the models for this, once")),
            done("Last, let's see how good it is at fixing code.")]),
        11: ("how-good-is-it", [
            title(11, "How good is it?", "Measured, not promised", "Here are the measured results, good and bad."),
            dict(type="bars", title=f"Mistakes really repaired, out of {n}", note="24 small tasks in JavaScript, Python, Rust and Go. Each repair had to pass a hidden test.",
                 bars=[[lab, b[k]["fixed"] / n, f"{b[k]['fixed']} of {n}"] for lab, k in (("1.5B model, all methods", "1.5b-chain"), ("1.5B model, first method only", "1.5b-patch-only"), ("0.5B model, all methods", "0.5b-chain"))],
                 say=f"On {n} small tasks that were not used for tuning, it really repaired {full['fixed']}. Every repair had to pass a hidden test. On this set, the first method alone did {'just as well' if b['1.5b-patch-only']['fixed'] == full['fixed'] else 'slightly better' if b['1.5b-patch-only']['fixed'] > full['fixed'] else 'slightly worse'}. The later methods helped on the practice tasks, but not here."),
            pts(f"It also has limits. {full['wrongly_claimed']} repair{'s' if full['wrongly_claimed'] != 1 else ''} passed the visible check, but {'were' if full['wrongly_claimed'] != 1 else 'was'} wrong. These tasks are small. And it was not measured against Claude or Codex, which use far larger models.", (f"{full['wrongly_claimed']} wrong repair{'s' if full['wrongly_claimed'] != 1 else ''} looked right", "Always read the change"), ("The tasks are small", "Large changes across many files are beyond a 1.5B model"), ("Not compared with Claude or Codex", "They use far larger models")),
            pts("Everything is open, so you can check it yourself, and help make it better.", ("python bench/run.py --split heldout", "Run the same test on your computer"), ("Add a rule, a language or a task", "See CONTRIBUTING.md")),
            done("Thank you for watching.")]),
    }


def spoken(s):
    for a, b in (("Fenvyr", "Fen veer"), ("fenvyr", "fen veer"), ("/sightaud", "sight aud"), ("SQL", "S Q L"), ("4K", "four K"), ("Math.random", "Math dot random"), ("/", " ")):
        s = s.replace(a, b)
    return s


def voices(num, scenes):
    import numpy as np, soundfile as sf
    from kokoro_onnx import Kokoro
    d = pathlib.Path(os.environ["KOKORO_DIR"])
    k = Kokoro(str(d / "kokoro-v1.0.int8.onnx"), str(d / "voices-v1.0.bin"))
    t, audio, sr = 0.0, [], 24000
    for s in scenes:
        s["start"], s["caps"], u = t, [], 0.45
        chunks = [np.zeros(int(u * sr), dtype="float32")]
        for sentence in re.split(r"(?<=[.?!]) +", s["say"]):
            a, sr = k.create(spoken(sentence), voice=VOICE, speed=1.0, lang="en-us")
            loud = np.flatnonzero(np.abs(a) > 0.01)
            a = a[max(0, loud[0] - 400):loud[-1] + 1500].astype("float32")
            # Long sentences become two captions, split by how much was said.
            bits = [sentence]
            if len(sentence) > 95:
                mid = min((m.start() for m in re.finditer(r" ", sentence)), key=lambda i: abs(i - len(sentence) / 2) - (18 if sentence[i - 1] == "," else 0))
                bits = [sentence[:mid], sentence[mid + 1:]]
            for bit in bits:
                u += len(a) / sr * len(bit) / sum(map(len, bits))
                s["caps"].append({"text": bit, "end": u})
            gap = np.zeros(int(0.28 * sr), dtype="float32")
            chunks += [a, gap]
            u += 0.28
            s["caps"][-1]["end"] = u
        need = 3.4 + 0.11 * min(len(s.get("lines", [])), 22) if s["type"] == "term" else 2.6
        tail = max(0.35, need - u)
        chunks.append(np.zeros(int(tail * sr), dtype="float32"))
        scene = np.concatenate(chunks)
        audio.append(scene)
        t += len(scene) / sr
        s["end"] = t
    wav = WORK / f"{num:02d}.wav"
    sf.write(wav, np.concatenate(audio), sr)
    return wav


def stamp(t):
    ms = round(t * 1000)
    return f"{ms // 3600000:02d}:{ms // 60000 % 60:02d}:{ms // 1000 % 60:02d},{ms % 1000:03d}"


def render(num):
    from playwright.sync_api import sync_playwright
    slug, scenes = lessons()[num]
    assert "Users" not in json.dumps(scenes), "a private folder name is in the recording"
    wav = voices(num, scenes)
    out = HERE / f"{num:02d}-{slug}.mp4"
    srt, i = [], 0
    for s in scenes:
        prev = 0.45
        for cap in s["caps"]:
            i += 1
            srt.append(f"{i}\n{stamp(s['start'] + prev)} --> {stamp(s['start'] + cap['end'])}\n{cap['text']}\n")
            prev = cap["end"]
    out.with_suffix(".srt").write_text("\n".join(srt), encoding="utf-8")
    total, shots = round(scenes[-1]["end"] * FPS), 0
    with sync_playwright() as p:
        b = p.chromium.launch()
        pg = b.new_page(viewport={"width": 1920, "height": 1080})
        errors = []
        pg.on("pageerror", lambda e: errors.append(str(e)))
        pg.goto((HERE / "stage.html").as_uri())
        pg.evaluate("v => { V = v }", scenes)
        for s in scenes:
            if s["type"] == "image":
                pg.evaluate("src => new Promise((ok, bad) => { const i = new Image(); i.onload = ok; i.onerror = () => bad('missing ' + src); i.src = src })", s["src"])
        ff = subprocess.Popen(["ffmpeg", "-y", "-loglevel", "error", "-f", "image2pipe", "-c:v", "mjpeg", "-framerate", str(FPS), "-i", "-", "-i", str(wav),
                               "-af", "loudnorm=I=-16:TP=-1.5:LRA=11", "-ar", "48000", "-c:v", "libx264", "-crf", "19", "-preset", "veryfast", "-tune", "animation", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "160k", "-shortest", "-movflags", "+faststart", str(out)], stdin=subprocess.PIPE)
        last, frame = None, b""
        for f in range(total):
            key = pg.evaluate(f"seek({(f + 0.5) / FPS})")
            if key != last:
                frame, last = pg.screenshot(type="jpeg", quality=93), key
                shots += 1
            ff.stdin.write(frame)
        ff.stdin.close()
        ff.wait()
        b.close()
    return f"{out.name}: {total / FPS:.0f}s, {total} frames, {shots} drawn, ffmpeg {ff.returncode}" + (f" PAGE ERRORS {errors[:2]}" if errors else "")


if __name__ == "__main__":
    nums = [int(a) for a in sys.argv[1:]] or sorted(lessons())
    with ProcessPoolExecutor(int(os.environ.get("WORKERS", 3))) as ex:
        for r in ex.map(render, nums):
            print(r, flush=True)
