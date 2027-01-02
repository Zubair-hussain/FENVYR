"""Checks the repositories in skills/repos.txt and writes what Fenvyr offers from them:

    python scripts/build_skills.py            asks GitHub again (needs the gh program, signed in)
    python scripts/build_skills.py --docs     only writes docs/SKILLS.md from the saved list

skills/catalog.json is built into the engine and docs/SKILLS.md explains it. Nothing in
either is edited by hand. The list names an exact commit of every repository, and only
what was read here at that commit is offered. No text of a skill is copied into Fenvyr
except the first words of its own description.
"""
import datetime
import json
import pathlib
import re
import subprocess
import sys
import tempfile
import urllib.parse
import urllib.request
from concurrent.futures import ThreadPoolExecutor

ROOT = pathlib.Path(__file__).resolve().parent.parent
LIST, CATALOG, DOC = ROOT / "skills" / "repos.txt", ROOT / "skills" / "catalog.json", ROOT / "docs" / "SKILLS.md"
CACHE = pathlib.Path(tempfile.gettempdir()) / "fenvyr-skills"
REPOS, EACH, LARGEST = 100, 40, 300_000
MAKERS = {"anthropics": "Anthropic", "openai": "OpenAI"}
# Names that say nothing about whose skills they are: the owner is used for the first kind, both for the second.
OWNER, BOTH = {"skills", "agent-skills", "claude-skills"}, {"plugins", "agents", "cli", "codex"}
# Commands of Fenvyr that are not in the list of plugin.rs.
ALSO_TAKEN = {"new", "talk", "cloud", "browse", "skills", "skill", "all", "version", "scout", "connect", "disconnect", "update",
              "access", "architect", "diagram", "humanize", "picture", "post", "seo", "storyboard", "tests", "youtube",
              "claude", "openai", "figma", "canva", "github", "gitlab", "notion", "slack"}
NOT_OFFERED = re.compile(r"(^|/)(tests?|fixtures?|evals?|examples?|templates?|archived?|deprecated|node_modules|benchmarks?)/", re.I)
INVISIBLE = re.compile("[\U000E0000-\U000E007F\u202A-\u202E\u2066-\u2069]")


def gh(*args, data=None):
    for turn in range(3):
        r = subprocess.run(["gh", "api", *args], capture_output=True, input=data, timeout=90)
        if r.returncode == 0:
            return json.loads(r.stdout)
    raise RuntimeError(r.stderr.decode("utf-8", "replace").strip()[:200])


def slug(t):
    return re.sub(r"[^a-z0-9]+", "-", t.lower()).strip("-")


def cut(t, n):
    t = " ".join(t.split())
    return t if len(t) <= n else t[: n - 1].rsplit(" ", 1)[0].rstrip(" ,.;:") + "…"


def header(text):
    """The fields between two lines of dashes, read the simple way skills write them."""
    m = re.match(r"\ufeff?---\s*\n(.*?)\n---", text.replace("\r\n", "\n"), re.S)
    out, lines, i = {}, (m[1].split("\n") if m else []), 0
    while i < len(lines):
        f = re.match(r"([A-Za-z][\w-]*):\s*(.*)$", lines[i])
        i += 1
        if not f:
            continue
        v, more = f[2].strip(), []
        while i < len(lines) and re.match(r"\s+\S", lines[i]):
            more.append(lines[i].strip())
            i += 1
        v = " ".join(more) if re.fullmatch(r"[|>][+-]?", v) else " ".join([v, *more])
        out[f[1].lower()] = v.strip().strip("\"'").strip()
    return out


def about_repos(names):
    """Stars, license and newest commit of every repository, in a few questions."""
    found = {}
    for a in range(0, len(names), 40):
        parts = [f'r{i}: repository(owner: "{n.split("/")[0]}", name: "{n.split("/")[1]}") {{ nameWithOwner stargazerCount isArchived '
                 'description licenseInfo { spdxId } defaultBranchRef { target { oid } } }' for i, n in enumerate(names[a:a + 40])]
        r = subprocess.run(["gh", "api", "graphql", "-f", "query={" + " ".join(parts) + "}"], capture_output=True, timeout=90)
        data = json.loads(r.stdout).get("data") or {}
        for i, n in enumerate(names[a:a + 40]):
            if data.get(f"r{i}"):
                found[n] = data[f"r{i}"]
            else:
                print(f"  {n}: not found")
    return found


def raw(repo, commit, path):
    f = CACHE / repo.replace("/", "__") / commit[:10] / (slug(path) + ".md")
    if f.exists():
        return f.read_text(encoding="utf-8")
    url = f"https://raw.githubusercontent.com/{repo}/{commit}/{urllib.parse.quote(path)}"
    for turn in range(3):
        try:
            with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "skills-list"}), timeout=20) as r:
                t = r.read(LARGEST + 1).decode("utf-8", "replace")
            f.parent.mkdir(parents=True, exist_ok=True)
            f.write_text(t, encoding="utf-8", newline="")
            return t
        except OSError:
            continue
    return ""


def paths_of(repo, commit):
    f = CACHE / repo.replace("/", "__") / commit[:10] / "tree.json"
    if f.exists():
        return json.loads(f.read_text(encoding="utf-8"))
    tree = gh(f"repos/{repo}/git/trees/{commit}?recursive=1")
    paths = [x["path"] for x in tree["tree"] if re.search(r"(^|/)SKILL\.md$", x["path"])]
    f.parent.mkdir(parents=True, exist_ok=True)
    f.write_text(json.dumps(paths), encoding="utf-8")
    return paths


def choose(repo, paths):
    """One path for each skill: many repositories keep copies for other programs."""
    best = {}
    for p in sorted(paths, key=lambda p: (any(d.startswith(".") for d in p.split("/")), p.count("/"), p)):
        if NOT_OFFERED.search(p) or not re.fullmatch(r"[A-Za-z0-9 ._/@+-]+", p):
            continue
        best.setdefault((p.split("/")[-2] if "/" in p else repo.split("/")[1]).lower(), p)
    return list(best.values())


def check(repo, info):
    try:
        commit = info["defaultBranchRef"]["target"]["oid"]
        paths = choose(repo, paths_of(repo, commit))
    except Exception as e:
        return repo, None, [f"cannot be read: {e}"]
    skills, left_out, seen = [], [], set()
    with ThreadPoolExecutor(8) as ex:
        list(ex.map(lambda p: raw(repo, commit, p), paths[: EACH + 5]))
    for p in paths[: EACH + 5]:
        if len(skills) == EACH:
            break
        text = raw(repo, commit, p)
        h = header(text)
        name = slug(h.get("name") or (p.split("/")[-2] if "/" in p else repo.split("/")[1]))
        why = ("no answer" if not text else "no description" if not h.get("description") else "too large" if len(text) > LARGEST
               else "its license keeps it to its maker's own products" if "proprietary" in h.get("license", "").lower()
               else "invisible characters" if INVISIBLE.search(text.replace("\U0001F3F4", "")) else "no usable name" if not re.fullmatch(r"(?=.*[a-z])[a-z0-9][a-z0-9-]{1,48}", name)
               else "same name twice" if name in seen else "")
        if why:
            left_out.append(f"{p}: {why}")
            continue
        seen.add(name)
        skills.append({"name": name, "path": p, "about": cut(re.sub(r"<[^>]+>", "", h["description"]), 110)})
    return repo, dict(commit=commit, total=len(paths), skills=skills), left_out


def build():
    names = [l.strip() for l in LIST.read_text(encoding="utf-8").splitlines() if l.strip() and not l.startswith("#")]
    info = about_repos(names)
    with ThreadPoolExecutor(6) as ex:
        found = list(ex.map(lambda n: check(n, info[n]), [n for n in names if n in info]))
    rows = []
    for repo, got, left_out in found:
        for l in left_out:
            print(f"  {repo} {l}")
        if got and got["skills"]:
            rows.append((repo, got))
        else:
            print(f"  {repo}: nothing to offer")
    rows.sort(key=lambda r: (r[0].split("/")[0] not in MAKERS, -info[r[0]]["stargazerCount"]))
    rows = rows[:REPOS]
    taken = set(re.findall(r'"([a-z]+)"', re.search(r"TAKEN: &\[&str\] = &\[(.*?)\];", (ROOT / "engine/src/plugin.rs").read_text(encoding="utf-8"), re.S)[1])) | ALSO_TAKEN
    taken |= {json.loads(p.read_text(encoding="utf-8"))["command"] for p in (ROOT / "plugins").glob("*/plugin.json")}
    shorts, calls, out = set(), set(), []
    for repo, got in rows:
        owner, name = (slug(x) for x in repo.split("/"))
        short = owner if name in OWNER else f"{owner}-{name}" if name in BOTH else name
        short = short if short not in shorts else f"{owner}-{name}"
        shorts.add(short)
        for s in got["skills"]:
            # The first repository with a name gets the short command.
            s["call"] = s["name"] if s["name"] not in calls | taken else f"{short}:{s['name']}"
            calls.add(s["call"])
        i = info[repo]
        lic = (i["licenseInfo"] or {}).get("spdxId") or "not stated"
        out.append(dict(short=short, repo=repo, about=cut(i["description"] or got["skills"][0]["about"], 150), **{"from": MAKERS.get(repo.split("/")[0], "")},
                        stars=i["stargazerCount"], license="its own" if lic == "NOASSERTION" else lic, commit=got["commit"], total=got["total"],
                        skills=[dict(call=s["call"], path=s["path"], about=s["about"]) for s in got["skills"]]))
    CATALOG.write_text(f'{{"checked":"{datetime.date.today()}","repos":[\n' + ",\n".join(json.dumps(r, ensure_ascii=False, separators=(",", ":")) for r in out) + "\n]}\n", encoding="utf-8", newline="\n")
    print(f"{len(out)} repositories, {sum(len(r['skills']) for r in out)} skills")


def docs():
    saved = json.loads(CATALOG.read_text(encoding="utf-8"))
    repos, day = saved["repos"], datetime.date.fromisoformat(saved["checked"])
    count = sum(len(r["skills"]) for r in repos)
    safe = lambda t: t.replace("|", "\\|").replace("<", "&lt;").replace("[", "\\[").replace("]", "\\]")
    by = {c: r for r in repos for c in (s["call"] for s in r["skills"])}
    o = ["# Skills: " + f"{count:,} commands from {len(repos)} popular repositories", "",
         "A skill is a page of instructions that teaches an assistant one job well: designing a page, reviewing code, writing a plan. "
         f"Fenvyr can call {count:,} skills that were written for Claude Code and Codex, from {len(repos)} of the most starred repositories on GitHub. Type a slash and the name.", "",
         "## Call a skill", "", "In the terminal app or the app window:", "", "```text", *EXAMPLES, "```", "",
         "From a script:", "", "```bash", 'fenvyr frontend-design "a landing page for a coffee shop"', "```", "",
         "If the request names a file of your project, the file is read too: `/NAME src/cart.js find the bug`.", "",
         "## Find a skill", "",
         "| Type | To |", "|---|---|", "| `/` and a few letters | see the commands that start with them |", "| `/skills` | see every repository |",
         "| `/skills landing page` | search names and descriptions |", "| `/skills superpowers` | see the skills of one repository |", "",
         "When two repositories have a skill of the same name, the first one in the table below gets the short name. The other is called with its repository in front, as in `/mattpocock:NAME`. That longer form works for every skill.", "",
         "## What happens when you call one", "",
         "1. The first call downloads one text file, the `SKILL.md`, from GitHub. GitHub sees that download, as with any page you open. Your question and your code are not in it.",
         "2. The file is kept in `~/.fenvyr/skills`, so later calls work without the internet. Delete the folder to remove the saved skills.",
         "3. The text goes to the model you use, together with your request.", "",
         "Every skill is fixed to one exact commit. If its author changes it later, nothing changes for you until this list is checked again.", "",
         "## What does not work", "",
         "- **Scripts, hooks and tools are never downloaded or run.** A skill that needs them gives you its advice, and the commands to run yourself.",
         "- **Long skills are cut.** A model on your computer gets the first 7,000 characters of a skill, because a long text takes minutes to read on an older laptop. Almost half of the skills are longer, and the answer says when one was cut. The cloud models get 30,000 characters.",
         "- **Small models follow long instructions less well** than the large ones these skills were written for.",
         "",
         "The skills belong to their authors and keep their own licenses. Fenvyr contains a list of them and not their texts. Being in the list does not mean that an author supports Fenvyr.", "",
         "## The repositories", "", f"Stars as GitHub showed them on {day.day} {day:%B %Y}.", "", "| Repository | Stars | Skills | License | About |", "|---|---:|---:|---|---|"]
    o += [f"| [{r['repo']}](https://github.com/{r['repo']}) | {r['stars']:,} | {len(r['skills'])} | {r['license']} | {safe(r['about'])} |" for r in repos]
    o += ["", "## Every skill", ""]
    for r in repos:
        o += [f"### {r['repo']}", "", f"{safe(r['about']).rstrip('.')}. [The version Fenvyr uses](https://github.com/{r['repo']}/tree/{r['commit']}).", ""]
        if r["total"] > len(r["skills"]):
            o += [f"{len(r['skills'])} of its {r['total']:,} skills can be called.", ""]
        o += ["| Call | What it does |", "|---|---|"]
        o += [f"| `/{s['call']}` | {safe(s['about'])} |" for s in r["skills"]] + [""]
    o += ["## Add a repository", "", "Add a line to [`skills/repos.txt`](../skills/repos.txt), run `python scripts/build_skills.py`, and send a pull request. "
          "The script reads every skill, leaves out those without a description or with hidden characters, and writes this page."]
    DOC.write_text("\n".join(o) + "\n", encoding="utf-8", newline="\n")
    missing = [e for e in EXAMPLES if e[1:].split()[0] not in by]
    if missing:
        sys.exit(f"the examples name skills that are not in the list: {missing}")
    print(f"wrote {DOC.relative_to(ROOT)}")


EXAMPLES = ["/frontend-design a landing page for a coffee shop", "/brainstorming an app that helps me learn Spanish", "/humanizer In today's fast-paced world, innovation is key."]

if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    if "--docs" not in sys.argv:
        build()
    docs()
