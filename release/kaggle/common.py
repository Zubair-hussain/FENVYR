"""What the three steps share: the way Fenvyr asks for a repair, and running code safely."""
import os, re, subprocess, sys, tempfile

TEST = "Reply with the corrected version of exactly these lines in one code block. Change only what the problem needs."


def question(lang, file, code, line, message, hint="", first=1):
    """The same words as `ask` in engine/src/fix.rs."""
    lines = code.split("\n")
    text = f"File: {file}\nProblem on line {line}: {message}\n"
    if 0 <= line - first < len(lines) and lines[line - first].strip():
        text += f"That line is: {lines[line - first].strip()}\n"
    if hint:
        text += f"Hint: {hint[:500]}\n"
    text += f"\nLines {first} to {first + len(lines) - 1} of the file:\n```{lang}\n{code}\n```\n\n{TEST}"
    system = f"You repair {lang} code. You reply with one code block and nothing else. You never delete working code, never add placeholder comments, and never silence an error instead of fixing it."
    return [{"role": "system", "content": system}, {"role": "user", "content": text}]


def code_block(answer):
    m = re.search(r"```[^\n]*\n(.*?)```", answer, re.S)
    return (m[1] if m else answer).rstrip()


def run(lang, code, seconds=6):
    """Runs a program in a folder of its own. Returns (worked, last line of the error, line number)."""
    with tempfile.TemporaryDirectory() as d:
        name = os.path.join(d, "task.js" if lang == "javascript" else "task.py")
        open(name, "w", encoding="utf-8").write(code)
        try:
            p = subprocess.run(["node", name] if lang == "javascript" else [sys.executable, "-I", name], cwd=d, capture_output=True, text=True, timeout=seconds, stdin=subprocess.DEVNULL, errors="replace")
        except subprocess.TimeoutExpired:
            return False, "the program did not finish", 0
    err = p.stderr.strip()
    # console.assert only prints, and node still reports success.
    if p.returncode == 0 and "Assertion failed" not in err:
        return True, "", 0
    last = next((l.strip() for l in reversed(err.split("\n")) if re.match(r"\s*\w*(Error|Exception|Interrupt|Exit)\b", l)), "") or ("Assertion failed" if "Assertion failed" in err else err.split("\n")[-1].strip())
    places = [int(n) for n in re.findall(r"task\.(?:py\", line |js:)(\d+)", err)]
    return False, last[:300], (places[-1] if lang == "python" else places[0]) if places else 0
