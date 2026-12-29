"""Step 1: makes the training examples. Usage: python data.py OUT.jsonl [--quick]

1. Real bug fixes: small commits from CommitPackFT (MIT) in nine languages.
2. Broken on purpose: programs from MBPP (CC-BY-4.0) get one small mistake. Their own
   tests are run, and a mistake is kept only if a test really fails because of it.
3. The same programs with a syntax mistake and the message Python gives for it.

HumanEvalPack and the held-out tasks of FenvyrBench are never used here: they are the exam.
"""
import ast, collections, difflib, json, random, sys
from concurrent.futures import ThreadPoolExecutor
from huggingface_hub import hf_hub_download
import pandas as pd
from common import question, run

QUICK = "--quick" in sys.argv
PER_LANGUAGE, MUTANTS = (30, 1) if QUICK else (900, 5)
LANGS = {"c": "c", "c++": "cpp", "rust": "rust", "go": "go", "javascript": "javascript", "jsx": "jsx", "typescript": "typescript", "python": "python", "java": "java"}
FIX = ("fix", "bug", "error", "crash", "wrong", "incorrect", "missing", "typo", "handle", "null", "undefined", "off by")
random.seed(7)


def commit(row, lang):
    old, new, why = row["old_contents"].rstrip().split("\n"), row["new_contents"].rstrip().split("\n"), row["subject"].strip()
    if not any(w in why.lower() for w in FIX) or len(why) > 160:
        return None
    ops = [o for o in difflib.SequenceMatcher(None, old, new, autojunk=False).get_opcodes() if o[0] != "equal"]
    if not ops:
        return None
    a, b, grown = ops[0][1], ops[-1][2], len(new) - len(old)
    if b - a > 12 or not 0 <= b - a + grown <= 14 or [l.strip() for l in old[a:b]] == [l.strip() for l in new[a:b + grown]]:
        return None
    # The lines around the mistake, as Fenvyr shows them.
    s, e = max(0, a - random.randint(4, 14)), min(len(old), b + random.randint(4, 14))
    before, after = old[s:e], new[s:e + grown]
    if len(after) < len(before) * .6 or max(map(len, before + after)) > 200:
        return None
    return {"kind": "commit", "lang": lang, "chat": question(lang, row["new_file"], "\n".join(before), min(a, len(old) - 1) + 1, why, first=s + 1), "answer": "\n".join(after)}


SWAP = {ast.Lt: "<=", ast.LtE: "<", ast.Gt: ">=", ast.GtE: ">", ast.Eq: "!=", ast.NotEq: "==", ast.Add: "-", ast.Sub: "+", ast.Mult: "+", ast.FloorDiv: "/", ast.Div: "//", ast.Mod: "//", ast.And: "or", ast.Or: "and", ast.In: "not in", ast.NotIn: "in"}
SIGN = {ast.Lt: "<", ast.LtE: "<=", ast.Gt: ">", ast.GtE: ">=", ast.Eq: "==", ast.NotEq: "!=", ast.Add: "+", ast.Sub: "-", ast.Mult: "*", ast.FloorDiv: "//", ast.Div: "/", ast.Mod: "%", ast.And: "and", ast.Or: "or", ast.In: "in", ast.NotIn: "not in"}


def mutants(src):
    """Every version of the program with one small mistake."""
    try:
        tree = ast.parse(src)
    except SyntaxError:
        return []
    starts, n = [0], 0
    for l in src.split("\n"):
        n += len(l) + 1; starts.append(n)
    if not src.isascii():
        return []
    pos = lambda line, col: starts[line - 1] + col
    out, names = [], sorted({x.id for x in ast.walk(tree) if isinstance(x, ast.Name) and isinstance(x.ctx, ast.Store)} | {x.arg for x in ast.walk(tree) if isinstance(x, ast.arg)})
    put = lambda a, b, text: out.append(src[:a] + text + src[b:])

    def between(left, right, op):
        a, b = pos(left.end_lineno, left.end_col_offset), pos(right.lineno, right.col_offset)
        i = src[a:b].find(SIGN.get(type(op), "\0"))
        if i >= 0:
            put(a + i, a + i + len(SIGN[type(op)]), SWAP[type(op)])
    for x in ast.walk(tree):
        if not hasattr(x, "lineno"):
            continue
        a, b = pos(x.lineno, x.col_offset), pos(x.end_lineno, x.end_col_offset)
        if isinstance(x, ast.Compare):
            between(x.left, x.comparators[0], x.ops[0])
        elif isinstance(x, ast.BinOp):
            between(x.left, x.right, x.op)
        elif isinstance(x, ast.BoolOp):
            between(x.values[0], x.values[1], x.op)
        elif isinstance(x, ast.Constant) and type(x.value) is int and abs(x.value) < 1000:
            put(a, b, str(x.value + 1)); put(a, b, str(x.value - 1) if x.value else "1")
        elif isinstance(x, ast.Constant) and type(x.value) is bool:
            put(a, b, str(not x.value))
        elif isinstance(x, ast.UnaryOp):
            put(a, pos(x.operand.lineno, x.operand.col_offset), "")
        elif isinstance(x, ast.Call) and len(x.args) == 1 and not x.keywords and isinstance(x.func, ast.Name) and x.func.id not in ("print", "range"):
            put(a, b, src[pos(x.args[0].lineno, x.args[0].col_offset):pos(x.args[0].end_lineno, x.args[0].end_col_offset)])   # sorted(x) becomes x
        elif isinstance(x, ast.Call) and not x.args and isinstance(x.func, ast.Attribute):
            put(a, b, src[a:pos(x.func.value.end_lineno, x.func.value.end_col_offset)])   # x.lower() becomes x
        elif isinstance(x, ast.Name) and isinstance(x.ctx, ast.Load) and x.id in names and len(names) > 1:
            put(a, b, random.choice([m for m in names if m != x.id]))
    return [m for m in dict.fromkeys(out) if m != src]


def program(row):
    src, tests = row.code.replace("\r", "").replace("\t", "    ").strip(), [t.strip() for t in row.test_list]
    setup = (getattr(row, "test_setup_code", "") or "") + "\n"
    if len(src) > 1800 or not run("python", setup + src + "\n" + "\n".join(tests))[0]:
        return []
    found, bad = [], mutants(src)
    random.Random(int(row.task_id)).shuffle(bad)
    for m in bad[:MUTANTS * 3]:
        for t in tests:
            ok, why, line = run("python", m + "\n" + t)
            if not ok:
                break
        else:
            continue
        size, top = m.count("\n") + 1, next((i for i, l in enumerate(m.split("\n"), 1) if l.startswith("def ")), 1)
        found.append({"kind": "test", "lang": "python", "chat": question("python", "task.py", m, line if 0 < line <= size else top, why, "this must hold: " + t), "answer": src})
        if len(found) == MUTANTS:
            break
    rng, lines = random.Random(int(row.task_id) + 1), src.split("\n")
    i = rng.randrange(len(lines)); marks = [k for k, ch in enumerate(lines[i]) if ch in ":()[]\"'="]
    if marks:
        k = rng.choice(marks); broken = "\n".join(lines[:i] + [lines[i][:k] + lines[i][k + 1:]] + lines[i + 1:])
        try:
            compile(broken, "task.py", "exec")
        except SyntaxError as e:
            found.append({"kind": "syntax", "lang": "python", "chat": question("python", "task.py", broken, e.lineno or 1, f"SyntaxError: {e.msg}"), "answer": src})
    return found


rows = []
for folder, lang in LANGS.items():
    path = hf_hub_download("bigcode/commitpackft", f"data/{folder}/data.jsonl", repo_type="dataset")
    every = open(path, encoding="utf-8").readlines(); random.shuffle(every); kept = []
    for l in every:
        e = commit(json.loads(l), lang)
        if e: kept.append(e)
        if len(kept) == PER_LANGUAGE: break
    rows += kept
mbpp = pd.concat(pd.read_parquet(hf_hub_download("google-research-datasets/mbpp", f"full/{s}-00000-of-00001.parquet", repo_type="dataset")) for s in ("prompt", "train", "validation", "test"))
if QUICK: mbpp = mbpp.head(40)
with ThreadPoolExecutor(4) as ex:
    for found in ex.map(program, mbpp.itertuples()):
        rows += found
random.shuffle(rows)
open(sys.argv[1], "w", encoding="utf-8").write("".join(json.dumps(r) + "\n" for r in rows))
for (kind, lang), n in sorted(collections.Counter((r["kind"], r["lang"]) for r in rows).items()): print(f"{kind:<8}{lang:<12}{n}")
print(len(rows), "examples")
