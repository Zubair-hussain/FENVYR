"""Writes the documentation from the project's own files: python scripts/build_docs.py

site/docs is the website and docs/reference is the same pages as Markdown, for GitHub.
Nothing in either is edited by hand. Change the guides, the rules, the error guide
or the source, then run this again.
"""
import html
import json
import pathlib
import re
import shutil

ROOT = pathlib.Path(__file__).resolve().parent.parent
SITE = "https://zubair-hussain.github.io/FENVYR/"
REPO = "https://github.com/Zubair-hussain/FENVYR"
OUT = ROOT / "site" / "docs"
CHAT = ('<script src="https://zubair-agent.vercel.app/widget/widget.js" '
        'data-context="fenvyr" data-color="#265c5f" data-name="Zubair" data-fullname="Zubair Hussain" defer></script>')
PAGES = {}  # path -> page


def read(p):
    return (ROOT / p).read_text(encoding="utf-8").replace("\r\n", "\n")


def slug(t):
    return re.sub(r"[^a-z0-9]+", "-", t.lower()).strip("-")[:70].strip("-") or "page"


def esc(t):
    return html.escape(str(t), quote=True)


def cut(t, n):
    t = " ".join(t.split())
    return t if len(t) <= n else t[: n - 1].rsplit(" ", 1)[0].rstrip(" ,.;:") + "…"


def code(t):
    # A bar marks where the rule file splits a made-up secret. <wbr> keeps the split,
    # so secret scanners do not mistake the example for a real key.
    return "<pre><code>" + "<wbr>".join(esc(x) for x in t.split("\u00a6")) + "</code></pre>"


def link(path, text):
    return ("a", path, text)


def add(path, section, title, desc, body, related=(), canonical=None):
    """`body` is HTML. Links inside it are written as {root}/path, from site/docs."""
    n = 2
    base = path
    while path in PAGES:
        path = base.removesuffix(".html") + f"-{n}.html"
        n += 1
    PAGES[path] = dict(path=path, section=section, title=title, desc=desc, body=body,
                       related=list(related), canonical=canonical)
    return path


# ---------------------------------------------------------------- Markdown
def inline(t, src):
    spans = []

    def keep(s):
        spans.append(s)
        return f"\0{len(spans) - 1}\0"

    def url(u):
        if re.match(r"https?:|mailto:|#", u):
            return u
        parts = (pathlib.PurePosixPath(src).parent / u).parts
        clean = []
        for p in parts:
            clean.pop() if p == ".." and clean else clean.append(p)
        return f"{REPO}/blob/main/{'/'.join(clean)}"

    t = re.sub(r"`([^`]+)`", lambda m: keep(f"<code>{esc(m[1])}</code>"), t)
    t = re.sub(r"!\[([^\]]*)\]\(([^)]+)\)", lambda m: keep(
        f'<img src="{esc(url(m[2]).replace("/blob/main/", "/raw/main/"))}" alt="{esc(m[1])}" loading="lazy">'), t)
    t = re.sub(r"\[([^\]]+)\]\(([^)]+)\)", lambda m: keep(f'<a href="{esc(url(m[2]))}">') + m[1] + keep("</a>"), t)
    t = esc(t).replace("&#x27;", "'")
    t = re.sub(r"\*\*(.+?)\*\*", r"<strong>\1</strong>", t)
    while "\0" in t:
        t = re.sub(r"\0(\d+)\0", lambda m: spans[int(m[1])], t)
    return t


def markdown(text, src):
    out, lines, i = [], text.split("\n"), 0
    cells = lambda row: [c.strip() for c in re.split(r"(?<!\\)\|", row.strip().strip("|"))]
    while i < len(lines):
        ln = lines[i]
        if ln.startswith("```"):
            j = i + 1
            while j < len(lines) and not lines[j].startswith("```"):
                j += 1
            out.append(code("\n".join(lines[i + 1:j])))
            i = j + 1
        elif ln.startswith("|"):
            rows = []
            while i < len(lines) and lines[i].startswith("|"):
                rows.append(lines[i])
                i += 1
            head, body = cells(rows[0]), [cells(r) for r in rows[2:]]
            t = "<div class=scroll><table>"
            if any(head):
                t += "<tr>" + "".join(f"<th>{inline(c, src)}</th>" for c in head) + "</tr>"
            t += "".join("<tr>" + "".join(f"<td>{inline(c, src)}</td>" for c in r) + "</tr>" for r in body)
            out.append(t + "</table></div>")
        elif m := re.match(r"(#{2,4}) (.*)", ln):
            out.append(f"<h{len(m[1])}>{inline(m[2], src)}</h{len(m[1])}>")
            i += 1
        elif m := re.match(r"(-|\d+\.) ", ln):
            tag, items = "ul" if m[1] == "-" else "ol", []
            while i < len(lines) and (m := re.match(r"(?:-|\d+\.) (.*)", lines[i])):
                items.append(m[1])
                i += 1
                while i < len(lines) and lines[i].startswith("  "):
                    items[-1] += " " + lines[i].strip()
                    i += 1
            out.append(f"<{tag}>" + "".join(f"<li>{inline(x, src)}</li>" for x in items) + f"</{tag}>")
        elif ln.strip():
            par = [ln]
            i += 1
            while i < len(lines) and lines[i].strip() and not re.match(r"```|\||#|- |\d+\. ", lines[i]):
                par.append(lines[i])
                i += 1
            out.append(f"<p>{inline(' '.join(par), src)}</p>")
        else:
            i += 1
    return "\n".join(out)


def plain(t):
    t = re.sub(r"```.*?```", " ", t, flags=re.S)
    t = re.sub(r"!?\[([^\]]*)\]\([^)]*\)", r"\1", t)
    return " ".join(re.sub(r"^\s*(\||#+|- |\d+\. ).*$", " ", t, flags=re.M).replace("**", "").replace("`", "").split())


# ---------------------------------------------------------------- Guides: one page per step
def guides():
    for file, name in [("INSTALL", "Install"), ("TUTORIAL", "Tutorial"), ("SKILLS", "Skills"), ("CLOUD", "Cloud models"), ("HOW_IT_WORKS", "How it works"),
                       ("BENCHMARKS", "Benchmarks"), ("TESTING", "Testing")]:
        src = f"docs/{file}.md"
        parts, fence = [[name, []]], False
        for ln in read(src).split("\n"):
            fence ^= ln.startswith("```")
            m = None if fence else re.match(r"#{2,3} (.*)", ln)
            if m:
                parts.append([m[1], []])
            elif not ln.startswith("# "):
                parts[-1][1].append(ln)
        for n, (head, lines) in enumerate(parts):
            body = "\n".join(lines).strip()
            if not body:
                continue
            step = re.sub(r"^\d+\. ", "", head)
            title = f"{name}: overview" if n == 0 else "Install it" if step == "Install" else step
            add(f"guides/{slug(name)}-{slug(step)}.html", name, title,
                f"{title}. {plain(body) or 'A step in the Fenvyr guide, with the commands to run.'}",
                markdown(body, src) + f'<p class=src><a href="{REPO}/blob/main/{src}">Source of this page: {src}</a></p>')


# ---------------------------------------------------------------- Commands, options, settings
def tutorial_examples(word):
    """Code blocks of the guides that use a command."""
    found = []
    for f in ["docs/TUTORIAL.md", "docs/INSTALL.md", "README.md"]:
        for block in re.findall(r"```\w*\n(.*?)```", read(f), re.S):
            if re.search(rf"(?<![\w-]){re.escape(word)}(?![\w-])", block) and block not in found:
                found.append(block)
    return found[:3]


def commands():
    help_text = re.search(r'const HELP: &str = "(.*?)";\n', read("engine/src/main.rs"), re.S)[1]
    help_text = help_text.replace('\\"', '"')
    block = help_text.split("\n\nUsage:")[1].split("\n\n")[1]
    for ln in block.split("\n"):
        m = re.match(r"\s{2}(.+?)\s{2,}(.+)", ln)
        if not m:
            continue
        use, about = m[1].strip(), m[2].strip()
        word = use.split()[0]
        add(f"commands/fenvyr-{slug(use)}.html", "Terminal commands", f"fenvyr {cut(use, 40)}",
            f"fenvyr {use}: {about}. How to run it from a terminal or a script, with its options.",
            f"<p>{esc(about[0].upper() + about[1:])}.</p><h2>Usage</h2>{code('fenvyr ' + use)}"
            + "".join(f"<h2>Example</h2>{code(b.strip())}" for b in tutorial_examples("fenvyr " + word))
            + "<p>Add <code>--json</code> to get the result as data, and <code>--root DIR</code> to run it on another folder.</p>")
    tui = read("ui/internal/tui/tui.go")
    for name, args, about in re.findall(r'\{"(/\w+)", "([^"]*)", "([^"]*)"\},', tui):
        use = f"{name} {args}".strip()
        add(f"commands/slash-{slug(name)}.html", "Commands inside Fenvyr", f"{name} command in Fenvyr",
            f"{name} in Fenvyr: {about}. What to type in the terminal app or the app window.",
            f"<p>{esc(about[0].upper() + about[1:])}.</p><h2>What to type</h2>{code(use)}"
            + "".join(f"<h2>Example</h2>{code(b.strip())}" for b in tutorial_examples(name))
            + "<p>Start Fenvyr with <code>fenvyr path/to/your/project</code>, or "
              "<code>fenvyr app path/to/your/project</code> for the window.</p>")


OPTIONS = {
    "--root": ("DIR", "Work on the project in DIR instead of the current folder."),
    "--json": ("", "Print the result as JSON, for scripts."),
    "--limit": ("N", "Return at most N results."),
    "--model": ("NAME", "Use the installed model called NAME."),
    "--methods": ("compiler,patch,context,loop", "Choose which repair methods /fix tries."),
    "--run": ('"CMD"', "Fix code until the command CMD, such as your tests, passes."),
    "--all": ("", "Fix every error found, not only one."),
    "--at": ("FILE:LINE", "Point to a line of a file."),
    "--tests": ("", "Include test code in the audit."),
    "--format": ("text|md|sarif", "Write the audit as plain text, Markdown or SARIF."),
    "--fail-on": ("critical|high|medium|low", "Exit with code 1 when the audit finds this severity or worse."),
    "--no-model": ("", "Do the work without a model."),
    "--regex": ("", "Treat the text of find as a regular expression."),
    "--four-k": ("", "Draw a 4K picture: it is drawn smaller and then enlarged."),
    "--shape": ("wide|tall|square", "Choose the shape of a picture."),
    "--seed": ("N", "Draw again with the same seed number."),
    "--seconds": ("N", "Set the length of a video."),
    "--music": ("FILE", "Use your own music in a video."),
    "--pictures": ("A,B", "Make a video from pictures you already have."),
    "--no-captions": ("", "Make a video without captions."),
    "--add": ("DIR", "Add a folder of documents to the offline documentation."),
    "--version": ("", "Print the version and stop."),
    "--help": ("", "Print the list of commands and stop."),
}

SETTINGS = {
    "FENVYR_HOME": ("Folder for models and settings. The default is ~/.fenvyr.", "engine/src/proc.rs"),
    "FENVYR_GALLERY": ("Folder for pictures and videos. The default is ~/Fenvyr.", "engine/src/create.rs"),
    "FENVYR_DEVICE": ("Graphics device for text models, such as Vulkan1. It is chosen for you by default.", "engine/src/model.rs"),
    "FENVYR_IMAGE_DEVICE": ("Device that draws pictures, such as Vulkan0. CPU uses the processor, which is much slower.", "engine/src/create.rs"),
    "FENVYR_GPU_LAYERS": ("How much of a text model goes to the graphics card. 0 uses only the processor.", "engine/src/model.rs"),
    "FENVYR_ENGINE": ("Path of the engine program that the interface starts.", "ui/internal/engine/engine.go"),
    "FENVYR_PORT": ("Port of the app window. It is random by default.", "ui/main.go"),
    "FENVYR_NO_BROWSER": ("Set to 1 to stop the app window opening by itself.", "ui/main.go"),
    "FENVYR_NO_UPDATE": ("Set to 1 so that Fenvyr does not look for new versions.", "ui/internal/update/update.go"),
    "FENVYR_CLAUDE_MODEL": ("The model that /claude asks, by the name Anthropic gives it.", "ui/internal/connect/models.go"),
    "FENVYR_OPENAI_MODEL": ("The model that /openai asks, by the name OpenAI gives it.", "ui/internal/connect/models.go"),
    "FENVYR_DEBUG": ("When set, each repair prints the prompt sent to the model and its reply.", "engine/src/fix.rs"),
    "FENVYR_DOWNLOAD": ("Address the install script downloads the release from. The default is the latest GitHub release.", "install.sh"),
    "FENVYR_BIN": ("Folder where install.sh puts the fenvyr command. The default is ~/.local/bin.", "install.sh"),
    "FENVYR_NO_PATH": ("Set to 1 so that the Windows install script does not change your PATH.", "install.ps1"),
}


def options_and_settings():
    for name, (value, about) in OPTIONS.items():
        use = f"{name} {value}".strip()
        add(f"options/{slug(name)}.html", "Options", f"{name} option of fenvyr",
            f"The {name} option of the fenvyr command. {about}",
            f"<p>{esc(about)}</p><h2>Usage</h2>{code('fenvyr COMMAND ' + use)}")
    for name, (about, src) in SETTINGS.items():
        add(f"settings/{slug(name)}.html", "Settings", f"{name} setting",
            f"{name}, an environment variable of Fenvyr. {about}",
            f"<p>{esc(about)}</p><h2>Windows, in PowerShell</h2>{code(f'$env:{name} = ' + chr(34) + 'value' + chr(34))}"
            f"<h2>macOS and Linux</h2>{code(f'export {name}=value')}"
            f'<p class=src>Read in <a href="{REPO}/blob/main/{src}">{src}</a>.</p>')


# ---------------------------------------------------------------- Plugins and connectors
OWN_WORDS = "<p>Write your own words, file or link after the command. Parts in [brackets] can be left out.</p>"


def plugins():
    for file in sorted(ROOT.glob("plugins/*/plugin.json")):
        d = json.loads(read(file.relative_to(ROOT)))
        name, about, folder = d["command"], d["about"], f"plugins/{file.parent.name}"
        args = d.get("args", "[path]")
        body = f"<p>{esc(about)}.</p><h2>In the terminal app or the app window</h2>{code(f'/{name} {args}')}"
        value = f'"{args.upper()}"' if d["kind"] == "prompt" else args.upper()
        body += f"<h2>From a terminal or a script</h2>{code(f'fenvyr {name} {value}')}{OWN_WORDS}"
        if d["kind"] == "audit":
            body += "<p>It needs no model and no internet.</p>"
        else:
            body += "<p>It needs a model. A model can be wrong, so read the answer before you use it.</p>"
        if name == "sightaud":
            body += '<p>Every rule has a page of its own in <a href="{root}audit/index.html">Audit rules</a>.</p>'
        elif d.get("rules"):
            rules = json.loads(read(f"{folder}/{d['rules']}"))
            body += f"<h2>The {len(rules)} rules</h2>" + "".join(
                f"<h3>{r['id']}: {esc(r['title'])}</h3><p>Severity: {r['severity']}. {esc(r['fix'])}</p>"
                + (f"<p>Reported:</p>{code(r['bad'])}" if r.get("bad") else "")
                + (f"<p>Accepted:</p>{code(r['good'])}" if r.get("good") else "") for r in rules)
        add(f"plugins/{slug(name)}.html", "Plugins", f"/{name} plugin", f"The /{name} plugin of Fenvyr. {about}.",
            body + f'<p class=src><a href="{REPO}/tree/main/{folder}">Source of this plugin: {folder}</a></p>')


def connectors():
    """Reads what each service in ui/internal/connect says about itself."""
    texts = {f.stem: read(f.relative_to(ROOT)) for f in ROOT.glob("ui/internal/connect/*.go")}
    order = re.search(r"Services = \[\]\*Service\{(.*?)\}", texts["connect"])[1].split(", ")
    found = {}
    for file, text in texts.items():
        for block in re.findall(r"&Service\{\n(.*?)\n\}", text, re.S):
            one = {k.lower(): json.loads(v) for k, v in re.findall(r'\b(Name|Title|About|Args|How|Link|env):\s*("(?:[^"\\]|\\.)*")', block)}
            found[one["name"]] = dict(one, file=file, fields=re.findall(r'\{"\w+", "([^"]*)", (?:true|false)\}', block))
    for name in order:
        s = found[name]
        title, use = s["title"], f"{name} {s['args']}"
        sent = ("Your question, the files you name with @, and the earlier questions and answers of the same chat with it. "
                "Files that usually hold secrets are refused.") if s["file"] == "models" else (
                f"Only what you type after the command, to find what you ask for. Fenvyr reads from {title} and changes nothing there.")
        add(f"connectors/{name}.html", "Connectors", f"{title} connector", f"Use {title} in Fenvyr with /{name}. {s['about']}.",
            f"<p>{esc(s['about'])}.</p><h2>Connect it once</h2>"
            f"<p>{esc(s['how'])}</p><p><a href=\"{esc(s['link'])}\">{esc(s['link'])}</a></p>"
            f"<p>In the app window, open Plugins and choose {title}. In a terminal:</p>{code(f'fenvyr connect {name}')}"
            f"<p>You are asked for: {esc(', '.join(s['fields']))}.</p><h2>Use it</h2>{code('/' + use)}"
            f"<p>From a terminal or a script:</p>{code('fenvyr ' + use)}{OWN_WORDS}"
            f"<h2>What is sent to {title}</h2><p>{esc(sent)} Nothing is sent before you connect it and type its command.</p>"
            "<h2>Where the key is kept</h2><p>In <code>~/.fenvyr/connect.json</code> on your computer. The file is not encrypted."
            + (f" If you set the variable <code>{s['env']}</code>, its key is used while none is connected here." if s.get("env") else "")
            + f"</p><h2>Disconnect it</h2><p>This removes the key from your computer.</p>{code(f'fenvyr disconnect {name}')}"
            f'<p class=src><a href="{REPO}/blob/main/ui/internal/connect/{s["file"]}.go">Source: ui/internal/connect/{s["file"]}.go</a></p>')


# ---------------------------------------------------------------- Languages and the audit
NAMES = {"c": "C", "cpp": "C++", "rust": "Rust", "go": "Go", "javascript": "JavaScript", "jsx": "JSX",
         "typescript": "TypeScript", "tsx": "TSX", "python": "Python", "java": "Java", "csharp": "C#",
         "kotlin": "Kotlin", "swift": "Swift", "php": "PHP", "ruby": "Ruby", "shell": "Shell", "sql": "SQL",
         "html": "HTML", "css": "CSS", "json": "JSON", "yaml": "YAML", "toml": "TOML",
         "markdown": "Markdown", "text": "Plain text"}
CHECKERS = {"rust": "cargo", "go": "go", "javascript": "Node.js 22 or newer",
            "typescript": "Node.js, with typescript in the project's node_modules",
            "tsx": "Node.js, with typescript in the project's node_modules",
            "jsx": "Node.js, with typescript in the project's node_modules",
            "python": "Python 3", "c": "clang or gcc", "cpp": "clang or gcc", "java": "javac"}
UNPROVEN = {"c", "cpp", "java", "typescript", "tsx", "jsx"}


def audit_and_languages():
    rules = json.loads(read("plugins/sightaud/rules.json"))
    exts = {}
    for found, lang in re.findall(r'((?:"[^"]+"(?: \| )?)+) => (\w+),', read("engine/src/lang.rs")):
        exts[lang.lower()] = ["." + e for e in re.findall(r'"([^"]+)"', found)]
    rule_path = {r["id"]: f"audit/{r['id'].lower()}-{slug(r['title'])}.html" for r in rules}
    cwes = {}
    for r in rules:
        cwes.setdefault(r.get("cwe"), []).append(r)

    def rule_list(items):
        return "<ul>" + "".join(
            f'<li><a href="{{root}}{rule_path[r["id"]]}">{r["id"]}: {esc(r["title"])}</a> ({r["severity"]})</li>'
            for r in items) + "</ul>"

    def examples(r, lang):
        out = ""
        if r.get("bad"):
            out += "<h2>Code the rule reports</h2>" + code(r["bad"])
        if r.get("good"):
            out += "<h2>Code it accepts</h2>" + code(r["good"])
        return out

    for r in rules:
        rid, title, sev, cwe = r["id"], r["title"], r["severity"], r.get("cwe")
        langs = r["languages"]
        many = len(langs) > 1
        lang_links = "".join(
            f'<li><a href="{{root}}audit/{rid.lower()}-in-{slug(NAMES.get(l, l))}-{l}.html">{NAMES.get(l, l)}</a></li>'
            for l in langs)
        facts = f"<p><strong>Severity:</strong> {sev}." + (
            f' <strong>Weakness:</strong> <a href="{{root}}audit/cwe-{cwe}.html">CWE-{cwe}</a>.' if cwe else "") + "</p>"
        add(rule_path[rid], "Audit rules", cut(f"{rid}: {title}", 58),
            f"Audit rule {rid} of /sightaud, severity {sev}: {title}. {r['fix']}",
            f"<p>{esc(title)}.</p>{facts}<h2>How to fix it</h2><p>{esc(r['fix'])}</p>{examples(r, None)}"
            + (f"<h2>By language</h2><ul>{lang_links}</ul>" if many else f"<p>Language: {NAMES.get(langs[0], langs[0])}.</p>")
            + "<h2>Run the audit</h2>" + code("fenvyr sightaud path/to/your/project"))
        if not many:
            continue
        for l in langs:
            n = NAMES.get(l, l)
            files = ", ".join(exts.get(l, []))
            add(f"audit/{rid.lower()}-in-{slug(n)}-{l}.html", f"Audit rules for {n}", cut(f"{title} in {n}", 58),
                f"{title} in {n}: how audit rule {rid} finds it, why it is rated {sev}, and how to fix it.",
                f"<p>Rule {rid} reads {n} files{f' ({files})' if files else ''}.</p>{facts}"
                f"<h2>How to fix it</h2><p>{esc(r['fix'])}</p>{examples(r, l)}"
                "<h2>Check your project</h2>" + code("fenvyr sightaud path/to/your/project --fail-on " + sev),
                related=[link(rule_path[rid], f"Rule {rid}")], canonical=rule_path[rid])

    for cwe, items in cwes.items():
        if cwe:
            add(f"audit/cwe-{cwe}.html", "Weaknesses", f"CWE-{cwe}: audit rules in Fenvyr",
                f"The /sightaud audit rules that report CWE-{cwe}: {'; '.join(r['title'] for r in items)}.",
                f'<p><a href="https://cwe.mitre.org/data/definitions/{cwe}.html">CWE-{cwe}</a> is reported by:</p>'
                + rule_list(items))

    for lang, name in NAMES.items():
        mine = [r for r in rules if lang in r["languages"]]
        tool = CHECKERS.get(lang)
        files = ", ".join(exts.get(lang, [])) or "none"
        body = f"<p>Files: <code>{esc(files)}</code></p><h2>Finding errors</h2>"
        body += (f"<p>With {esc(tool)}, Fenvyr runs the real checker. Without it, only built-in checks run, "
                 "and Fenvyr says so.</p>") if tool else "<p>There is no compiler check for these files.</p>"
        if lang in UNPROVEN:
            body += ("<p>The compiler checks for C, C++, Java and TypeScript types are written and their output "
                     "parsers are tested, but they have not been run against the real compilers yet.</p>")
        body += "<h2>Audit rules</h2>" + (rule_list(mine) if mine else "<p>No audit rule reads these files yet.</p>")
        add(f"languages/{lang}.html", "Languages", f"{name} support in Fenvyr",
            f"{name} in Fenvyr: file types {files}, {len(mine)} audit rules, "
            + (f"errors found with {tool}." if tool else "no compiler check."), body)


# ---------------------------------------------------------------- Error guide
def errors():
    for head, body in re.findall(r"^## (.+?)\n(.*?)(?=^## |\Z)", read("knowledge/errors.md"), re.M | re.S):
        keys, lang, title = [x.strip() for x in head.rsplit("|", 2)]
        keys = [k.strip() for k in keys.split(";") if k.strip()]
        name = NAMES.get(lang, lang.capitalize())
        first = None
        for key in keys:
            path = f"errors/{slug(lang)}-{slug(key)}.html"
            others = "".join(f"<li><code>{esc(k)}</code></li>" for k in keys if k != key)
            path = add(path, f"{name} errors", cut(f"{name} error: {key}", 58),
                       f"{name} error “{key}”: {title}. {plain(body)}",
                       f"<p><strong>{esc(title)}.</strong></p><h2>The message contains</h2>{code(key)}"
                       f"<h2>How to fix it</h2>{markdown(body.strip(), 'knowledge/errors.md')}"
                       + (f"<h2>The same advice applies to</h2><ul>{others}</ul>" if others else "")
                       + "<h2>Ask Fenvyr about your own error</h2>" + code('fenvyr explain "paste the error here"'),
                       canonical=first)
            first = first or path


# ---------------------------------------------------------------- Source reference
FUNC = re.compile(r"^(\s*)(?:(?:pub(?:\([^)]*\))? )?(?:async )?(?:unsafe )?fn|func(?: \([^)]*\))?)\s+(\w+)")


def source():
    files = sorted([*ROOT.glob("engine/src/**/*.rs"), *ROOT.glob("ui/**/*.go")])
    texts = {f.relative_to(ROOT).as_posix(): read(f.relative_to(ROOT)).split("\n") for f in files}

    callers = {}
    for r, ls in texts.items():
        for x in ls:
            if not FUNC.match(x):
                for name in re.findall(r"\b(\w+)\(", x):
                    callers.setdefault(name, {})[r] = True

    def comment_above(lines, i, marks):
        got = []
        i -= 1
        while i >= 0 and lines[i].strip().startswith("#["):
            i -= 1
        while i >= 0 and lines[i].strip().startswith(marks):
            got.insert(0, re.sub(r"^\s*//[/!]? ?", "", lines[i]))
            i -= 1
        return " ".join(got).strip()

    for rel, lines in texts.items():
        stem = slug(rel.replace("engine/src/", "engine-").replace("ui/internal/", "ui-").rsplit(".", 1)[0])
        head = []
        for ln in lines:
            if not ln.startswith("//") or ln.startswith("//go:"):
                if head:
                    break
                continue
            head.append(re.sub(r"^//[/!]? ?", "", ln))
        about = " ".join(head).strip()
        listed = []
        for i, ln in enumerate(lines):
            m = FUNC.match(ln)
            if not m:
                continue
            indent, name = m[1], m[2]
            end = i
            if not (ln.rstrip().endswith("}") and ln.count("{") == ln.count("}")):
                while end + 1 < len(lines):
                    end += 1
                    if lines[end] == indent + "}":
                        break
            body = lines[i:end + 1]
            if len(body) > 60:
                body = body[:60] + [f"// … {end - i - 59} more lines"]
            note = comment_above(lines, i, ("//",))
            sig = ln.strip().split(" {")[0]
            # Names such as `new` or `run` are too common to tell callers apart.
            used = [] if len(name) < 5 else list(callers.get(name, ()))
            url = f"{REPO}/blob/main/{rel}#L{i + 1}-L{end + 1}"
            path = add(f"source/{stem}-{slug(name)}.html", "Source reference", cut(f"{name} in {rel}", 62),
                       f"{name} in {rel}. {note or 'Signature, source code and callers of this function in Fenvyr.'}",
                       (f"<p>{esc(note)}</p>" if note else "")
                       + f"<h2>Signature</h2>{code(sig)}<h2>Source</h2>{code(chr(10).join(body))}"
                       + (("<h2>Called from</h2><ul>" + "".join(
                           f'<li><a href="{REPO}/blob/main/{u}">{u}</a></li>' for u in used) + "</ul>") if used else "")
                       + f'<p class=src><a href="{url}">{rel}, lines {i + 1} to {end + 1}</a></p>',
                       related=[link(f"source/{stem}.html", rel)])
            listed.append((path, name, note))
        add(f"source/{stem}.html", "Source files", f"{rel}: source of Fenvyr",
            f"{rel} in Fenvyr. {about or f'The {len(listed)} functions of this file, each with its source.'}",
            (f"<p>{esc(about)}</p>" if about else "") + "<h2>Functions</h2><ul>" + "".join(
                f'<li><a href="{{root}}{p}"><code>{n}</code></a> {esc(cut(c, 120))}</li>' for p, n, c in listed)
            + f'</ul><p class=src><a href="{REPO}/blob/main/{rel}">{rel} on GitHub</a></p>')


# ---------------------------------------------------------------- Markdown, for reading on GitHub
MD = ROOT / "docs" / "reference"


def to_markdown(body, path):
    """Turns the few tags used above back into Markdown. Tables stay as HTML, which GitHub shows."""
    up, blocks = "../" * path.count("/"), []

    def target(u):
        if not u.startswith("{root}") and re.match(r"[a-z]+:|#", u):
            return u
        u = re.sub(r"(^|/)index\.html$", r"\1README.md", u.replace("{root}", up))
        return u.removesuffix(".html") + ".md" if u.endswith(".html") else u

    def fence(m):
        text = html.unescape(m[1].replace("<wbr>", "<wbr/>"))
        if "<wbr/>" in text:  # A made-up secret stays split, so it is written as HTML.
            blocks.append(f"<pre><code>{m[1]}</code></pre>")
        else:
            ticks = "````" if "```" in text else "```"
            blocks.append(f"{ticks}\n{text}\n{ticks}")
        return f"\n\n\0{len(blocks) - 1}\0\n\n"

    t = re.sub(r"<pre><code>(.*?)</code></pre>", fence, body, flags=re.S)
    t = re.sub(r'href="([^"]*)"', lambda m: f'href="{target(m[1])}"', t)
    t = re.sub(r"<div class=scroll>(<table>.*?</table>)</div>", lambda m: f"\n\n{m[1]}\n\n", t, flags=re.S)
    parts = re.split(r"(<table>.*?</table>)", t, flags=re.S)
    for i in range(0, len(parts), 2):
        x = parts[i]
        x = re.sub(r"<code>(.*?)</code>", lambda m: f"`{html.unescape(m[1])}`".replace("<", "&#60;") if "<" not in html.unescape(m[1]) else m[0], x)
        x = re.sub(r'<a href="([^"]*)">(.*?)</a>', r"[\2](\1)", x, flags=re.S)
        x = re.sub(r"<strong>(.*?)</strong>", r"**\1**", x)
        x = re.sub(r"<h([2-4])>(.*?)</h\1>", lambda m: f"\n\n{'#' * int(m[1])} {m[2]}\n\n", x)
        x = re.sub(r"<ol>(.*?)</ol>", lambda m: "\n\n" + "".join(f"{n}. {v}\n" for n, v in enumerate(re.findall(r"<li>(.*?)</li>", m[1], re.S), 1)) + "\n", x, flags=re.S)
        x = re.sub(r"<li>(.*?)</li>", r"- \1\n", x, flags=re.S)
        x = re.sub(r"</?ul>", "\n\n", x)
        x = re.sub(r"<p[^>]*>(.*?)</p>", r"\n\n\1\n\n", x, flags=re.S)
        parts[i] = x
    t = re.sub(r"\n{3,}", "\n\n", "".join(parts)).strip()
    return re.sub(r"\0(\d+)\0", lambda m: blocks[int(m[1])], t)


def write_markdown():
    shutil.rmtree(MD, ignore_errors=True)
    for path, p in PAGES.items():
        name = re.sub(r"(^|/)index\.html$", r"\1README.md", path)
        name = name.removesuffix(".html") + (".md" if name.endswith(".html") else "")
        up = "../" * path.count("/")
        see = "".join(f"- [{r[2]}]({up}{r[1].removesuffix('.html')}.md)\n" for r in p["related"])
        text = (f"# {esc(p['title'])}\n\n[Documentation]({up}README.md) · {p['section']}\n\n"
                f"{to_markdown(p['body'], path)}\n" + (f"\n## See also\n\n{see}" if see else ""))
        target = MD / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8", newline="\n")


# ---------------------------------------------------------------- Writing
CSS = """@font-face{font-family:Display;src:url(../fonts/source-serif.woff2) format("woff2");font-weight:200 900;font-display:swap}
@font-face{font-family:Geist;src:url(../fonts/geist.woff2) format("woff2");font-weight:100 900;font-display:swap}
@font-face{font-family:Mono;src:url(../fonts/jetbrains-mono.woff2) format("woff2");font-weight:100 800;font-display:swap}
:root{--paper:#f2f0ec;--ink:#1d2221;--soft:#56605e;--line:#d5d6d1;--sea:#c4dbd9;--teal:#265c5f;--fox:#c4502c;--card:#fbfaf7}
*{box-sizing:border-box}body{margin:0;background:var(--paper);color:var(--ink);font:400 17px/1.6 Geist,system-ui,sans-serif}
a{color:inherit;text-underline-offset:.22em;text-decoration-thickness:1px}a:hover{color:var(--fox)}
header{display:flex;gap:26px;flex-wrap:wrap;align-items:center;max-width:920px;margin:0 auto;padding:18px 22px;font-size:15.5px}
header a{text-decoration:none}header a:first-child{display:inline-flex;gap:10px;align-items:center;font:500 25px/1 Display,Georgia,serif;margin-right:auto}
main{max-width:860px;margin:10px auto 40px;padding:56px clamp(20px,7vw,84px);background:var(--card);border:1px solid var(--line);border-radius:4px 14px 14px 4px;box-shadow:inset 14px 0 22px -18px #0004,0 18px 40px -28px #0006}
footer{max-width:860px;margin:0 auto;padding:0 22px 90px;color:var(--soft);font-size:14.5px;text-align:center}
h1,h2,h3{font-family:Display,Georgia,serif;font-weight:340;letter-spacing:-.022em;line-height:1.12}
h1{font-size:clamp(32px,4.4vw,50px);margin:6px 0 26px}h2{font-size:27px;margin:36px 0 12px}h3{font-size:21px}
pre{background:#161b1a;color:#f4f6f4;padding:14px 18px;border-radius:12px;overflow-x:auto;font-size:13.5px}
code,pre{font-family:Mono,ui-monospace,Consolas,monospace;font-variant-ligatures:none}code{font-size:.88em;overflow-wrap:anywhere}img{max-width:100%;height:auto}
.scroll{overflow-x:auto}table{border-collapse:collapse}td,th{border:1px solid var(--line);padding:6px 10px;text-align:left;vertical-align:top}
.crumbs{margin:0;color:var(--fox);font-size:13px;letter-spacing:.16em;text-transform:uppercase}.src{color:var(--soft);font-size:14.5px}
.toc{list-style:none;margin:0;padding:0}.toc li{margin:5px 0}.toc a{display:flex;align-items:baseline;gap:8px;text-decoration:none}
.toc .dots{flex:1;min-width:24px;border-bottom:2px dotted var(--line)}.toc .no{color:var(--soft);font-variant-numeric:tabular-nums}
.toc .name{overflow-wrap:anywhere;min-width:0}
.chapter{margin:38px 0 8px;border-top:1px solid var(--line);padding-top:22px}.chapter h2{margin:0 0 4px;font-size:30px}
.chapter h2 a{text-decoration:none}.chapter>p{margin:0 0 12px;color:var(--soft)}
.turn{display:flex;justify-content:space-between;gap:16px;align-items:baseline;margin-top:48px;border-top:1px solid var(--line);padding-top:18px;font-size:14.5px}
::-webkit-scrollbar{width:12px;height:12px}::-webkit-scrollbar-track,::-webkit-scrollbar-corner{background:transparent}
::-webkit-scrollbar-thumb{background:var(--teal);border:3px solid transparent;background-clip:padding-box;border-radius:8px}
@supports not selector(::-webkit-scrollbar){*{scrollbar-color:var(--teal) transparent}}
.turn>*{flex:1}.turn>:nth-child(2){flex:0;color:var(--soft);font-family:Display,Georgia,serif;font-size:18px}.turn>:last-child{text-align:right}
"""

ROMAN = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"]


def toc(items):
    """Lines of a contents page: name, dotted leader, page number."""
    return "<ol class=toc>" + "".join(
        f'<li><a href="{{root}}{path}"><span class=name>{esc(name)}</span><span class=dots></span>'
        f'<span class=no>{PAGES[path]["folio"]}</span></a></li>' for path, name in items) + "</ol>"


def make_book(folders, about):
    """Puts the pages in reading order, numbers them and writes the contents pages."""
    order = ["index.html"]
    for folder, groups in folders.items():
        order += [f"{folder}/index.html"] + [p["path"] for _, items in groups for p in items]
    for n, path in enumerate(order):
        PAGES[path]["folio"] = n + 1
        PAGES[path]["turn"] = (order[n - 1] if n else None, order[n + 1] if n + 1 < len(order) else None)
    front = "<p>A free, open-source coding assistant that runs on your own computer.</p>"
    for c, (folder, groups) in enumerate(folders.items()):
        title, text = about[folder]
        parts = [(items[0]["path"], name) for name, items in groups]
        front += (f'<section class=chapter><p class=crumbs>Chapter {ROMAN[c]}</p>'
                  f'<h2><a href="{{root}}{folder}/index.html">{title}</a></h2><p>{text}</p>'
                  # A chapter with very many sections lists only its first page here.
                  + toc(parts if 1 < len(parts) <= 8 else [(f"{folder}/index.html", f"All of {title.lower()}")])
                  + "</section>")
        page = PAGES[f"{folder}/index.html"]
        page["section"] = f"Chapter {ROMAN[c]}"
        page["heading"] = title
        page["toc"] = f"<p>{text}</p>" + "".join(
            f"<h2>{esc(name)}</h2>" + toc([(p["path"], p["title"]) for p in items]) for name, items in groups)
    PAGES["index.html"].update(section="Fenvyr documentation", heading="Contents", toc=front)


def render(p, title_tag, desc):
    path = p["path"]
    depth = path.count("/")
    up = "../" * depth
    url = SITE + "docs/" + path.removesuffix("index.html")
    canonical = SITE + "docs/" + p["canonical"] if p["canonical"] else url
    ld = {"@context": "https://schema.org", "@graph": [
        {"@type": "TechArticle", "headline": p["title"], "description": desc, "url": url, "inLanguage": "en",
         "isPartOf": {"@type": "WebSite", "name": "Fenvyr", "url": SITE}},
        {"@type": "BreadcrumbList", "itemListElement": [
            {"@type": "ListItem", "position": i + 1, "name": n, "item": u} for i, (n, u) in enumerate(
                [("Fenvyr", SITE), ("Documentation", SITE + "docs/"), (p["title"], url)] if path != "index.html"
                else [("Fenvyr", SITE), ("Documentation", url)])]}]}
    rel = "".join(f'<li><a href="{up}{r[1]}">{esc(r[2])}</a></li>' for r in p["related"])
    body = p.get("toc", p["body"]).replace("{root}", up)
    before, after = p["turn"]
    turn = "".join([
        f'<span><a rel="prev" href="{up}{before}">← {esc(cut(PAGES[before]["title"], 34))}</a></span>' if before else "<span></span>",
        f'<span>{p["folio"]}</span>',
        f'<span><a rel="next" href="{up}{after}">{esc(cut(PAGES[after]["title"], 34))} →</a></span>' if after else "<span></span>"])
    return f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{esc(title_tag)}</title>
<meta name="description" content="{esc(desc)}">
<meta name="robots" content="index, follow">
<link rel="canonical" href="{canonical}">
<meta property="og:type" content="article">
<meta property="og:site_name" content="Fenvyr">
<meta property="og:title" content="{esc(title_tag)}">
<meta property="og:description" content="{esc(desc)}">
<meta property="og:url" content="{url}">
<meta property="og:image" content="{SITE}share.jpg">
<link rel="icon" href="{up}../icon.svg" type="image/svg+xml">
<link rel="stylesheet" href="{up}docs.css">
<script type="application/ld+json">{json.dumps(ld, ensure_ascii=False).replace("<", chr(92) + "u003c")}</script>
</head>
<body>
<header><a href="{up}../index.html"><img src="{up}../icon.svg" alt="" width="28" height="28">Fenvyr</a><a href="{up}index.html">Contents</a><a href="{up}../index.html#install">Install</a><a href="{REPO}">GitHub</a></header>
<main>
<p class="crumbs">{esc(p["section"])}</p>
<h1>{esc(p.get("heading", p["title"]))}</h1>
{body}
{f"<h2>See also</h2><ul>{rel}</ul>" if rel else ""}
<nav class="turn" aria-label="Pages">{turn}</nav>
</main>
<footer>Fenvyr is free and open source, under the MIT license.</footer>
{CHAT}
</body>
</html>
"""


def main():
    guides()
    commands()
    plugins()
    connectors()
    options_and_settings()
    audit_and_languages()
    errors()
    source()

    sections = {}
    for p in PAGES.values():
        sections.setdefault(p["section"], []).append(p)
    # One index page per folder keeps every page two clicks from the start.
    folders = {}
    for name, items in sections.items():
        folders.setdefault(items[0]["path"].split("/")[0], []).append((name, items))
    about = {"guides": ("Guides", "Install, use and understand Fenvyr, one step on each page."),
             "commands": ("Commands", "Every terminal command and every command inside Fenvyr."),
             "plugins": ("Plugins", "Every plugin that comes with Fenvyr, and the rules of those that check web pages."),
             "connectors": ("Connectors", "Online services you can connect: what each does, and what is sent to it."),
             "options": ("Options", "Every option of the fenvyr command."),
             "settings": ("Settings", "The environment variables that change how Fenvyr and its installers work."),
             "audit": ("Audit rules", "Every rule of the /sightaud audit, by rule, language and weakness."),
             "languages": ("Languages", "What Fenvyr can do in each language."),
             "errors": ("Error guide", "Common compiler and runtime errors, and how to fix them."),
             "source": ("Source reference", "Every source file and function of the engine and the interface.")}
    top = ""
    for folder, groups in folders.items():
        title, text = about[folder]
        body = f"<p>{text}</p>" + "".join(
            f"<h2>{esc(name)}</h2><ul>" + "".join(
                f'<li><a href="{{root}}{p["path"]}">{esc(p["title"])}</a></li>' for p in items) + "</ul>"
            for name, items in groups)
        count = sum(len(i) for _, i in groups)
        add(f"{folder}/index.html", "Documentation", f"{title}: Fenvyr documentation",
            f"{title} of Fenvyr, the offline coding assistant. {text}", body)
        top += f'<li><a href="{folder}/index.html">{title}</a> ({count} pages): {text}</li>'
    add("index.html", "Fenvyr", "Fenvyr documentation",
        "Documentation for Fenvyr, the free coding assistant that runs on your own computer: "
        "guides, commands, settings, audit rules, errors and source.", f"<ul>{top}</ul>")

    make_book(folders, about)
    shutil.rmtree(OUT, ignore_errors=True)
    OUT.mkdir(parents=True)
    (OUT / "docs.css").write_text(CSS, encoding="utf-8", newline="\n")
    titles, descs, listed = set(), set(), []
    for path, p in PAGES.items():
        title = cut(p["title"], 61)
        title = title if "Fenvyr" in title else f"{title} | Fenvyr"
        n = 2
        while title in titles:
            title = f"{cut(p['title'], 55)} ({n}) | Fenvyr"
            n += 1
        titles.add(title)
        desc = cut(p["desc"], 165)
        if len(desc) < 50:
            desc = cut(f"{desc} Part of the Fenvyr documentation.", 165)
        if desc in descs:
            desc = cut(f"{p['title']}. {desc}", 165)
        descs.add(desc)
        target = OUT / path
        target.parent.mkdir(exist_ok=True)
        target.write_text(render(p, title, desc), encoding="utf-8", newline="\n")
        if not p["canonical"]:
            listed.append((path, p, desc))

    write_markdown()

    urls = "".join(f"  <url><loc>{SITE}docs/{path.removesuffix('index.html')}</loc></url>\n" for path, _, _ in listed)
    (ROOT / "site" / "sitemap-docs.xml").write_text(
        '<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n'
        f"{urls}</urlset>\n", encoding="utf-8", newline="\n")
    # For language models: every page with one line about it. See https://llmstxt.org
    (OUT / "llms.txt").write_text(
        "# Fenvyr documentation\n\n> A free, open-source coding assistant that runs on your own computer.\n"
        "\nQuestions: the chat on every page is answered by https://zubair-agent.vercel.app\n"
        + "".join(
            f"\n## {name}\n\n" + "".join(f"- [{p['title']}]({SITE}docs/{path}): {desc}\n" for path, p, desc in listed if p["section"] == name)
            for name in dict.fromkeys(p["section"] for _, p, _ in listed)),
        encoding="utf-8", newline="\n")
    print(f"{len(PAGES)} pages, {len(listed)} in the sitemap")
    for folder, groups in folders.items():
        print(f"  {folder:<10} {sum(len(i) for _, i in groups)}")


if __name__ == "__main__":
    main()
