"""Writes the next version into the files that hold it, and prints it.

Prints nothing when no file of the program changed since the last version.
A version in package.json that is higher than the last one is used as it is,
so the owner can still choose one. With --test it checks itself in a new folder.
"""
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

# What users install. Guides, the site and the videos do not need a new version.
PROGRAM = ["engine", "ui", "plugins", "knowledge", "docs/languages", "npm", "scripts/setup.ps1", "scripts/setup.sh",
           "install.ps1", "install.sh", "package.json", "THIRD_PARTY_NOTICES.md"]
TAG = re.compile(r"v(\d+)\.(\d+)\.(\d+)")


def git(*args):
    return subprocess.run(["git", *args], check=True, capture_output=True, text=True, encoding="utf-8").stdout.strip()


def put(path, pattern, version):
    text = Path(path).read_bytes().decode()
    new, count = re.subn(pattern, lambda m: m[1] + version + m[2], text, count=1)
    if count != 1:
        sys.exit(f"{path} does not hold a version where it should")
    Path(path).write_bytes(new.encode())


def following():
    tags = [tuple(map(int, m.groups())) for m in map(TAG.fullmatch, git("tag").split()) if m]
    written = tuple(map(int, re.search(r'"version": "(\d+)\.(\d+)\.(\d+)"', Path("package.json").read_text("utf-8")).groups()))
    if not tags:
        return written
    last = max(tags)
    base = git("merge-base", "v%d.%d.%d" % last, "HEAD")
    if subprocess.run(["git", "diff", "--quiet", base, "HEAD", "--", *PROGRAM]).returncode == 0:
        return None
    return max(written, (*last[:2], last[2] + 1))


def main():
    version = following()
    if version is None:
        return ""
    version = "%d.%d.%d" % version
    put("package.json", r'("version": ")[^"]+(")', version)
    put("engine/Cargo.toml", r'(\nversion = ")[^"]+(")', version)
    put("engine/Cargo.lock", r'(name = "fenvyr-engine"\r?\nversion = ")[^"]+(")', version)
    return version


def test():
    def change(path, text):
        Path(path).parent.mkdir(parents=True, exist_ok=True)
        Path(path).write_text(text, "utf-8")
        git("add", "-A")
        git("commit", "-qm", "test: " + path)

    def release():
        """Does what the workflow does."""
        version = main()
        if version:
            git("commit", "-qam", "release: " + version)
            git("tag", "v" + version)
            git("checkout", "-q", "main")
        return version

    with tempfile.TemporaryDirectory() as folder:
        os.chdir(folder)
        git("init", "-qb", "main")
        for k, v in {"user.name": "test", "user.email": "test@example.com", "commit.gpgsign": "false", "core.autocrlf": "false"}.items():
            git("config", k, v)
        change("package.json", '{ "version": "0.1.9" }')
        change("engine/Cargo.toml", '[package]\nname = "fenvyr-engine"\nversion = "0.1.9"\n')
        change("engine/Cargo.lock", '[[package]]\nname = "a"\nversion = "1.0.0"\n\n[[package]]\nname = "fenvyr-engine"\nversion = "0.1.9"\n')
        git("tag", "v0.1.9")
        git("checkout", "-q", "main")
        steps = [("docs/INSTALL.md", "a guide", ""), ("ui/main.go", "one line", "0.1.10"), (None, None, ""), ("README.md", "text", ""),
                 ("plugins/a/plugin.json", "{}", "0.1.11"), ("package.json", '{ "version": "0.2.0" }', "0.2.0"), ("ui/main.go", "two", "0.2.1")]
        for path, text, want in steps:
            if path:
                change(path, text)
            git("checkout", "-q", "--detach")
            got = release()
            git("checkout", "-q", "main")
            assert got == want, f"{path}: got {got!r}, want {want!r}"
        lock = git("show", "v0.2.1:engine/Cargo.lock")
        assert 'name = "a"\nversion = "1.0.0"' in lock and 'name = "fenvyr-engine"\nversion = "0.2.1"' in lock
        assert '"0.2.0"' in Path("package.json").read_text("utf-8"), "main was changed"
        os.chdir(Path(__file__).resolve().parent)


if __name__ == "__main__":
    test() if sys.argv[1:] == ["--test"] else print(main())
