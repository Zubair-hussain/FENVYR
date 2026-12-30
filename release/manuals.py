"""Makes docs/languages from the official manuals. Usage: python release/manuals.py FOLDER_WITH_THE_CLONES [PACK]
       python release/manuals.py --pack FILE     puts docs/languages into one file for Fenvyr

Nothing is written by hand here: every page is the original text, turned into plain Markdown.
One topic is one file, and every file ends with where it comes from and its licence.
"""
import collections, html, pathlib, re, shutil, sys

IN = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else None; ROOT = pathlib.Path(__file__).resolve().parents[1]; OUT = ROOT / "docs" / "languages"
pages = {}


def slug(s): return re.sub(r"[^a-z0-9]+", "-", re.sub(r"[`*]", "", s.lower()).replace("c++", "cpp").replace("#", "sharp")).strip("-")[:70].strip("-") or "page"


def put(where, title, body, source, licence, whole=False):
    title = re.sub(r"\s*\{#[^}]*\}", "", title)
    body = re.sub(r"^(#+ .*?)\s*\{#[^}]*\}[ \t]*$", r"\1", fences(body, slug(where[0])), flags=re.M)
    body = re.sub(r"^\s*:::.*$", "", body, flags=re.M)
    if len(body) > 6000 and not whole and len(parts := split("# \n" + body, 2)) > 2:   # one topic, one file
        put(where, title, parts[0][1], source, licence, True)
        for t, b in parts[1:]: put([*where, t], f"{title}: {re.sub('`', '', t)}", b, source, licence, True)
        return
    body = re.sub(r"\n{3,}", "\n\n", "\n".join(l.rstrip() for l in body.replace("\r", "").split("\n"))).strip()
    if len(re.sub(r"\W", "", body)) < 120: return   # only a heading or a list of links
    parts = [slug(p) for p in where]; key = "/".join(parts); n = 2
    while key in pages: key = "/".join(parts) + f"-{n}"; n += 1
    pages[key] = f"# {title}\n\n{body}\n\n---\nSource: {source}. Licence: {licence}.\n"


def fences(text, lang):
    """Every code block starts with a plain language name."""
    out, inside = [], False
    for l in text.split("\n"):
        m = re.match(r"(\s*)(`{3,}|~{3,})(.*)", l)
        if m and not inside:
            word = re.match(r"[\w+#-]*", m[3].strip())[0]
            if lang == "rust" and (not word or word in ("compile_fail", "ignore", "no_run", "should_panic", "edition2018", "edition2021", "edition2024", "text") and word != "text"): word = "rust"
            if lang == "python" and word in ("", "pycon", "python3", "pycon3"): word = "python"
            l = m[1] + m[2] + word; inside = m[2]
        elif m and inside and m[2].startswith(inside) and not m[3].strip(): inside = False
        out.append(l)
    return "\n".join(out)


def myst(text, f):
    """LLVM's Markdown has marks of its own."""
    text = re.sub(r"\A```\{title\}.*?^```\n", "", text, flags=re.S | re.M); text = re.sub(r"^\(.*\)=\n", "", text, flags=re.M)
    def block(m):
        kind, arg, inner = m[2], m[3].strip(), re.sub(r"\A(:[\w-]+:.*\n)+\n?", "", m[4])
        if kind in ("code-block", "code", "sourcecode"): return f"```{arg}\n{inner}```\n"
        if kind in ("option", "envvar", "function", "describe"): return f"**`{arg}`**\n\n{inner}"
        if kind in ("note", "warning", "tip", "important", "caution", "seealso"): return f"**{kind.capitalize()}:** {inner}"
        return ""
    for _ in range(2): text = re.sub(r"^([`:]{3,})\{([\w-]+)\}([^\n]*)\n(.*?)^\1[ \t]*$\n?", block, text, flags=re.S | re.M)
    return re.sub(r"\{[\w:-]+\}`([^`<]*?)(?:\s*<[^`>]*>)?`", r"`\1`", text)


def read(f): return f.read_text(encoding="utf-8", errors="replace").replace("\r\n", "\n")


def front(text):
    m = re.match(r"---\n(.*?)\n---\n", text, re.S)
    if not m: return {}, text
    return {k: v.strip().strip("\"'") for k, v in re.findall(r"^([\w-]+):[ \t]*(.*)$", m[1], re.M)}, text[m.end():]


def outside_code(text, change):
    """Changes the prose and leaves the code blocks as they are."""
    return "".join(p if i % 2 else change(p) for i, p in enumerate(re.split(r"(^[ \t]*```.*?^[ \t]*```[ \t]*$)", text, flags=re.M | re.S)))


def headed(body, title):
    """Takes the first heading as the title, if there is one."""
    m = re.match(r"\s*#{1,3}\s+(.+?)\s*(?:\{#.*\}|\{/\*.*\*/\})?\n", body)
    return (m[1], body[m.end():]) if m else (title, body)


# --- MDN: names in double braces become plain names
def mdn(text):
    def macro(m):
        name, args = m[1].lower(), re.findall(r'"((?:[^"\\]|\\.)*)"|\'((?:[^\'\\]|\\.)*)\'', m[2] or ""); args = [a or b for a, b in args]
        if name in ("jsxref", "domxref", "cssxref", "htmlelement", "svgelement", "httpheader", "httpmethod", "httpstatus", "glossary", "mathmlelement", "svgattr", "csp", "webextapiref", "rfc"):
            word = args[1] if len(args) > 1 and args[1] else args[0] if args else ""
            if name in ("htmlelement", "svgelement", "mathmlelement"): word = f"<{word}>"
            return word if name in ("glossary", "rfc") else f"`{word}`"
        return {"optional_inline": "(optional)", "deprecated_inline": "(deprecated)", "experimental_inline": "(experimental)", "non-standard_inline": "(not standard)", "readonlyinline": "(read-only)", "deprecated_header": "> This is deprecated. Do not use it in new code.\n", "non-standard_header": "> This is not standard.\n", "seecompattable": "> This is experimental.\n"}.get(name, "")
    text = outside_code(text, lambda p: re.sub(r"\]\((/en-US/[^)]*)\)", r"](https://developer.mozilla.org\1)", re.sub(r"\{\{\s*([\w-]+)\s*(?:\((.*?)\))?\s*\}\}", macro, p, flags=re.S)))
    text = re.sub(r"^```(\w+)[^\n]*$", r"```\1", text, flags=re.M)
    # Tables and links that MDN fills in on its website are empty here.
    return re.sub(r"^## (Specifications|Browser compatibility|See also)\n.*?(?=^## |\Z)", "", text, flags=re.M | re.S)


# Every browser object has its page. Only these also have one for each of their parts.
OFTEN = set("""abortcontroller abortsignal blob canvasrenderingcontext2d canvas_api console crypto document element event eventtarget
fetch_api file filereader formdata headers history htmlcanvaselement htmlelement htmlformelement htmlinputelement indexeddb_api
intersection_observer_api intersectionobserver keyboardevent location mouseevent mutationobserver navigator node nodelist notification
performance pointerevent request resizeobserver response storage url urlsearchparams web_storage_api web_workers_api websocket
websockets_api window worker""".split())


def from_mdn():
    base = IN / "mdn" / "files" / "en-us" / "web"
    for f in sorted(base.rglob("index.md")):
        rel = f.parent.relative_to(base).parts; head, body = front(read(f))
        if head.get("page-type", "").endswith(("landing-page", "listing-page")) or len(rel) < 2: continue
        if rel[0] == "api" and len(rel) > 2 and rel[1] not in OFTEN: continue
        lang = {"javascript": "javascript", "css": "css", "html": "html", "api": "browser"}[rel[0]]
        rest = [r for r in rel[1:] if r not in ("reference", "global_objects")]
        put([lang, *(rest or [rel[-1]])], head.get("title", rel[-1]), mdn(body), f"MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/{head.get('slug', '')}", "CC BY-SA 2.5, code examples CC0")


# --- reStructuredText (Python and LLVM)
def rst(text):
    lines, out, order, i = text.split("\n"), [], [], 0
    bar = lambda s: len(s) >= 3 and re.fullmatch(r"([=\-~^\"'*+#`.:])\1+", s.strip()) is not None
    title = None
    def heading(name, mark):
        nonlocal title
        if mark not in order: order.append(mark)
        level = order.index(mark) + 1
        if title is None: title = name; return
        out.extend(["", "#" * min(6, max(2, level)) + " " + name, ""])
    while i < len(lines):
        l = lines[i]
        if bar(l) and i + 2 < len(lines) and lines[i + 1].strip() and bar(lines[i + 2]) and l.strip()[0] == lines[i + 2].strip()[0]:
            heading(lines[i + 1].strip(), "o" + l.strip()[0]); i += 3; continue
        if l.strip() and not l.startswith(" ") and i + 1 < len(lines) and bar(lines[i + 1]) and len(lines[i + 1].strip()) >= min(3, len(l.strip())) and not bar(l):
            heading(l.strip(), lines[i + 1].strip()[0]); i += 2; continue
        m = re.match(r"(\s*)\.\. ([\w:+-]+)::\s*(.*)", l)
        code = m and m[2] in ("code-block", "code", "sourcecode", "highlight", "doctest", "testcode", "productionlist") and m[2] != "highlight"
        if code or (not m and l.rstrip().endswith("::") and not l.lstrip().startswith("..")):
            indent = len(l) - len(l.lstrip())
            if not code: 
                said = l.rstrip()[:-1] if not l.rstrip().endswith(" ::") else l.rstrip()[:-3]
                if said.strip(" :"): out.append(said)
            j, block = i + 1, []
            while j < len(lines) and (not lines[j].strip() or len(lines[j]) - len(lines[j].lstrip()) > indent): block.append(lines[j]); j += 1
            while block and (not block[0].strip() or re.match(r"\s*:[\w-]+:", block[0])): block.pop(0)
            while block and not block[-1].strip(): block.pop()
            if block:
                cut = min(len(b) - len(b.lstrip()) for b in block if b.strip()); lang = m[3].strip() if code and m[2] != "productionlist" else ""
                out += ["", "```" + (lang if re.fullmatch(r"[\w+#-]+", lang) else ""), *(b[cut:] for b in block), "```", ""]
            i = j; continue
        if m:
            kind, rest, pad = m[2].split(":")[-1], m[3], m[1]
            if kind in ("function", "method", "class", "attribute", "exception", "data", "module", "classmethod", "staticmethod", "macro", "type", "member", "option", "cmdoption", "opcode", "decorator", "describe", "coroutinefunction", "coroutinemethod", "var", "struct", "enum", "enumerator", "envvar"):
                out += ["", f"{pad}**`{rest}`**", ""]
            elif kind in ("note", "warning", "tip", "important", "caution", "seealso", "admonition", "impl-detail"): out.append(f"{pad}**{ {'seealso': 'See also', 'impl-detail': 'CPython detail'}.get(kind, kind.capitalize())}:** {rest}")
            elif kind in ("versionadded", "versionchanged", "deprecated"): out.append(f"{pad}{ {'versionadded': 'New in', 'versionchanged': 'Changed in', 'deprecated': 'Deprecated since'}[kind]} version {rest}")
            elif kind in ("index", "toctree", "image", "figure", "raw", "highlight", "include", "literalinclude", "contents", "meta", "only", "tabularcolumns", "currentmodule", "sectionauthor", "moduleauthor", "program", "audit-event", "availability"):
                j, indent = i + 1, len(pad)
                if kind not in ("only",):
                    while j < len(lines) and (not lines[j].strip() or len(lines[j]) - len(lines[j].lstrip()) > indent): j += 1
                i = j; continue
            i += 1; continue
        if re.match(r"\s*\.\.(\s|$)", l):   # a comment or a target
            j, indent = i + 1, len(l) - len(l.lstrip())
            while j < len(lines) and lines[j].strip() and len(lines[j]) - len(lines[j].lstrip()) > indent: j += 1
            i = j; continue
        if re.match(r"\s*:(sup)?(option|noindex|no-index|platform|synopsis|deprecated|async|abstractmethod|canonical|widths|header-rows|no-[\w-]+)\S*:", l): i += 1; continue
        out.append(l); i += 1
    text = "\n".join(out)
    def prose(p):
        p = re.sub(r":[\w:+.-]+:`~?!?([^`<]*?)\s*<[^`>]*>`", r"`\1`", p); p = re.sub(r":[\w:+.-]+:`[~!]?([^`]*)`", r"`\1`", p); p = re.sub(r"`!(?=\w)", "`", p)
        p = re.sub(r"``(.+?)``", r"`\1`", p); p = re.sub(r"`([^`<]+?)\s*<(https?://[^`>]+)>`__?", r"[\1](\2)", p)
        return re.sub(r"\|(\w+)\|", r"\1", re.sub(r"`([^`]+)`__?\b", r"\1", p))
    return title, outside_code(text, prose)


def from_rst(folder, lang, name, url, licence, group=lambda r: r, skip=()):
    base = IN / folder
    for f in sorted(base.rglob("*.rst")):
        rel = f.relative_to(base).with_suffix("").parts
        if rel[0] in skip or rel[-1] in ("index", "list", "contents"): continue
        title, body = rst(read(f))
        if title: put([lang, *group(rel)], re.sub(r":\w+:`!?([^`]*)`|`+", r"\1", title), body, f"{name}, {url.format('/'.join(rel))}", licence)


# --- Markdown books
def from_md(folder, lang, name, url, licence, group=lambda r: r, skip=(), change=lambda t, f: t, ends=(".md", ".mdx")):
    base = IN / folder
    for f in sorted(p for p in base.rglob("*") if p.suffix in ends):
        rel = f.relative_to(base).with_suffix("").parts
        if rel[-1].lower() in ("summary", "readme", "title-page") or set(rel) & set(skip): continue
        head, body = front(change(read(f), f)); title, body = headed(body, head.get("title") or rel[-1].replace("-", " ").replace("_", " "))
        put([lang, *group(rel)], title, re.sub(r"<!--.*?-->|\{/\*.*?\*/\}", "", body, flags=re.S), f"{name}, {url.format('/'.join(rel))}", licence)


def book(text, f):
    """Puts the example files of the Rust books into the page."""
    def there(m):
        p = (f.parent / m[1].split(":")[0]).resolve(); part = m[1].split(":")[1:]
        if not p.is_file(): return ""
        t = read(p)
        if part and part[0].isdigit(): t = "\n".join(t.split("\n")[int(part[0]) - 1:int(part[1]) if len(part) > 1 and part[1].isdigit() else None])
        elif part:
            a = re.search(rf"ANCHOR: {re.escape(part[0])}\n(.*?)^[^\n]*ANCHOR_END: {re.escape(part[0])}$", t, re.S | re.M); t = a[1] if a else t
        return re.sub(r"^[^\n]*ANCHOR(_END)?:[^\n]*\n?", "", t, flags=re.M).rstrip()
    text = re.sub(r"\{\{#(?:rustdoc_)?include ([^}\s]+)\}\}", there, text)
    text = re.sub(r"</?(Listing|span|img|a)\b[^>]*>", "", text)
    # A leading "# " hides a line on the website; without the mark it would look like a heading.
    text = re.sub(r"(^```rust.*?^```)", lambda m: re.sub(r"^# ?(?!\[|!)", "", m[1], flags=re.M), text, flags=re.M | re.S)
    return re.sub(r"^```rust[^\n]*$", "```rust", text, flags=re.M)


def web(text):
    """The Go manual is partly HTML."""
    text = re.sub(r"<!--.*?-->|<(script|style|svg)\b.*?</\1>", "", text, flags=re.S)
    text = re.sub(r"<pre[^>]*>(.*?)</pre>", lambda m: "\n```go\n" + re.sub(r"<[^>]+>", "", m[1]).strip("\n") + "\n```\n", text, flags=re.S)
    def prose(p):
        p = re.sub(r"<h([1-6])[^>]*>(.*?)</h\1>", lambda m: "\n\n" + "#" * int(m[1]) + " " + " ".join(re.sub(r"<[^>]+>", "", m[2]).split()) + "\n\n", p, flags=re.S)
        p = re.sub(r"<code[^>]*>(.*?)</code>", r"`\1`", p, flags=re.S); p = re.sub(r"<li[^>]*>\s*", "\n- ", p); p = re.sub(r"</?(p|ul|ol|dl|table|tr|dt)\b[^>]*>", "\n\n", p)
        return re.sub(r"</?[a-zA-Z][^>]*>", "", p)
    return html.unescape(outside_code(text, prose))


def split(text, level):
    """One file for each heading of this level or above."""
    now, out, fenced = None, [], False
    for l in text.split("\n"):
        if l.startswith("```"): fenced = not fenced
        m = None if fenced else re.match(r"(#{1,%d}) (.*)" % level, l)
        if m: now = [re.sub(r"\s*(\{#[^}]*\}|\{/\*.*?\*/\})\s*$", "", m[2]), []]; out.append(now)
        elif now: now[1].append(l)
    return [(re.sub(r'<a name="[^"]*"></a>', "", t).strip(), "\n".join(b)) for t, b in out]


def everything():
    from_mdn()
    from_rst("python/Doc", "python", "Python documentation", "https://docs.python.org/3/{}.html", "PSF License 2, examples 0BSD", skip=("whatsnew", "includes", "tools", "data", "deprecations", "improve-page", "improve-page-nojs", "about", "bugs", "copyright", "license"))
    rust = "MIT or Apache-2.0"
    from_md("rustbook/src", "rust", "The Rust Programming Language", "https://doc.rust-lang.org/book/{}.html", rust, lambda r: ("book", *r), change=book)
    from_md("rustref/src", "rust", "The Rust Reference", "https://doc.rust-lang.org/reference/{}.html", rust, lambda r: ("reference", *r), change=lambda t, f: re.sub(r"^r\[[\w.-]+\]\n?", "", book(t, f), flags=re.M))
    from_md("rustex/src", "rust", "Rust by Example", "https://doc.rust-lang.org/rust-by-example/{}.html", rust, lambda r: ("examples", *r), change=book)
    from_md("rustcodes/compiler/rustc_error_codes/src/error_codes", "rust", "Rust error codes", "https://doc.rust-lang.org/error_codes/{}.html", rust, lambda r: ("errors", *r), change=lambda t, f: f"# {f.stem}\n\n" + book(t, f))
    from_md("rustcodes/src/doc/rustc/src", "rust", "The rustc book", "https://doc.rust-lang.org/rustc/{}.html", rust, lambda r: ("compiler", *r), skip=("platform-support",), change=book)
    go = "BSD 3-Clause, text CC BY 4.0"
    for f, name in (("go_spec.html", "specification"), ("go_mem.html", "memory-model")):
        p = IN / "gospec" / "doc" / f
        if p.exists():
            for t, b in split(web(front(re.sub(r"<!--\{.*?\}-->", "", read(p), flags=re.S))[1]), 3): put(["go", name, t], t, b, f"The Go project, https://go.dev/ref/{'spec' if 'spec' in f else 'mem'}", go)
    from_md("goweb/_content/doc", "go", "The Go project", "https://go.dev/doc/{}", go, change=lambda t, f: web(re.sub(r"<!--\{(.*?)\}-->", lambda m: "---\ntitle: " + (re.search(r'"Title":\s*"([^"]*)"', m[1]) or ["", ""])[1] + "\n---\n", t, count=1, flags=re.S)), skip=("devel", "security", "contrib"), ends=(".md", ".html"))
    from_md("ts/packages/documentation/copy/en", "typescript", "TypeScript documentation by Microsoft", "https://www.typescriptlang.org/docs/{}.html", "CC BY 4.0, code MIT", skip=("handbook-v1",))
    clean = lambda t, f: re.sub(r"^</?(Intro|YouWillLearn|Pitfall|Note|DeepDive|Sandpack|Recipes|Solution|Hint|Challenges|InlineToc|Diagram|DiagramGroup|Recap|LearnMore|Canary|Experimental|RSC|Deprecated|NextMajor|Wip|ConsoleBlock\w*)\b[^>]*>\s*$", "", re.sub(r"\s*\{/\*.*?\*/\}", "", t), flags=re.M)
    from_md("react/src/content", "react", "React documentation by Meta", "https://react.dev/{}", "CC BY 4.0", change=clean)
    from_md("node/doc/api", "nodejs", "Node.js documentation", "https://nodejs.org/api/{}.html", "MIT", skip=("all", "index", "documentation"))
    llvm = "Apache-2.0 with LLVM exceptions"
    from_md("llvm/clang-tools-extra/docs/clang-tidy/checks", "cpp", "clang-tidy by the LLVM project", "https://clang.llvm.org/extra/clang-tidy/checks/{}.html", llvm, lambda r: ("checks", *r), skip=("list",), change=myst)
    from_md("llvm/clang/docs", "cpp", "Clang documentation by the LLVM project", "https://clang.llvm.org/docs/{}.html", llvm, lambda r: ("clang", *r), skip=("tools", "CommandGuide", "index", "ReleaseNotes"), change=myst)
    p = IN / "guidelines" / "CppCoreGuidelines.md"
    if p.exists():
        for t, b in split(read(p), 3): put(["cpp", "guidelines", t], t, b, "C++ Core Guidelines by Bjarne Stroustrup, Herb Sutter and contributors, https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines", "their own MIT-style licence, in docs/languages/licences")
    from_md("errorprone/docs/bugpattern", "java", "Error Prone by Google", "https://errorprone.info/bugpattern/{}", "Apache-2.0", lambda r: ("mistakes", *r), change=lambda t, f: f"# {f.stem}\n\n" + t)
    from_md("eslint/docs/src/rules", "javascript", "ESLint", "https://eslint.org/docs/latest/rules/{}", "MIT", lambda r: ("rules", *r), change=lambda t, f: re.sub(r"^:::.*$", "", t, flags=re.M))
    from_md("tseslint/packages/eslint-plugin/docs/rules", "typescript", "typescript-eslint", "https://typescript-eslint.io/rules/{}", "MIT", lambda r: ("rules", *r), change=lambda t, f: re.sub(r"^(</?Tabs?(Item)?\b.*|import .*;)$", "", t, flags=re.M))


if __name__ == "__main__":
    if sys.argv[1] == "--pack":
        found = sorted(f for f in OUT.rglob("*.md") if f.parent != OUT and f.parent.name != "licences")
        with open(sys.argv[2], "w", encoding="utf-8", newline="\n") as o:
            for f in found: o.write("\x1e" + f.relative_to(OUT).as_posix()[:-3] + "\n" + f.read_text(encoding="utf-8"))
        sys.exit(f"{len(found)} pages in {sys.argv[2]}" if not found else 0)
    everything()
    if len(sys.argv) > 2:   # the same pages in one file, which Fenvyr reads much faster
        with open(sys.argv[2], "w", encoding="utf-8", newline="\n") as o: o.writelines(f"\x1e{k}\n{pages[k]}" for k in sorted(pages))
    if OUT.exists(): shutil.rmtree(OUT)
    for key, text in pages.items():
        # A page may have the name of a folder: it goes inside, as README does on GitHub.
        f = OUT / (key + ".md"); f.parent.mkdir(parents=True, exist_ok=True); f.write_text(text, encoding="utf-8", newline="\n")
    (OUT / "licences").mkdir(parents=True, exist_ok=True)
    for d in sorted(IN.iterdir()):
        for l in [*d.glob("LICENSE*"), *d.glob("COPYING*"), *d.glob("COPYRIGHT")]: 
            if l.is_file(): (OUT / "licences" / f"{d.name}-{l.stem}.txt").write_text(read(l), encoding="utf-8", newline="\n")
    n = collections.Counter(k.split("/")[0] for k in pages); size = sum(len(t.encode()) for t in pages.values())
    for lang, c in n.most_common(): print(f"{lang:<12}{c:>6} pages")
    print(f"{len(pages)} pages, {size / 1e6:.1f} MB")
    names = dict(browser="Browser APIs", cpp="C and C++", css="CSS", go="Go", html="HTML", java="Java", javascript="JavaScript", nodejs="Node.js", python="Python", react="React", rust="Rust", typescript="TypeScript")
    credit = collections.defaultdict(set)
    for k, t in pages.items(): credit[k.split("/")[0]].add(re.search(r"\nSource: (.*?), https?://.*?\. Licence: (.*)\.\n\Z", t)[1])
    table = "\n".join(f"| [{names[l]}]({l}) | {n[l]:,} | {'; '.join(sorted(credit[l]))} |" for l in sorted(n))
    (OUT / "README.md").write_text(f"""# Language manuals

{len(pages):,} pages, one for each topic: a loop, a type, a function, an error code, a checker's rule. Fenvyr reads them without the internet, with `/docs python for loop` for example.

The text is from the official manuals. Long chapters are split by topic and turned into plain Markdown, nothing is added. **These pages are not under Fenvyr's MIT licence.** The end of every page names its source and licence, and the full licences are in [licences](licences).

| Language | Pages | From |
|---|---|---|
{table}

To build the folder again from newer manuals, see `release/manuals.py`.
""", encoding="utf-8", newline="\n")
