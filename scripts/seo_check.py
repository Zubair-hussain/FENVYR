"""Checks the basics search engines need on every page of the site."""
import pathlib
import sys
from html.parser import HTMLParser


class Page(HTMLParser):
    def __init__(self):
        super().__init__()
        self.lang = self.description = self.canonical = ""
        self.title = ""
        self.headings = 0
        self.in_title = False

    def handle_starttag(self, tag, attrs):
        a = {k: v or "" for k, v in attrs}
        if tag == "html":
            self.lang = a.get("lang", "")
        elif tag == "title" and not self.title:
            self.in_title = True
        elif tag == "h1":
            self.headings += 1
        elif tag == "meta" and a.get("name") == "description":
            self.description = a.get("content", "")
        elif tag == "link" and a.get("rel") == "canonical":
            self.canonical = a.get("href", "")

    def handle_endtag(self, tag):
        if tag == "title":
            self.in_title = False

    def handle_data(self, data):
        if self.in_title:
            self.title += data


def problems(path):
    page = Page()
    page.feed(path.read_text(encoding="utf-8"))
    if not page.lang:
        yield "no lang on <html>"
    if not 10 <= len(page.title.strip()) <= 70:
        yield f"title is {len(page.title.strip())} characters, want 10 to 70"
    if not 50 <= len(page.description) <= 170:
        yield f"description is {len(page.description)} characters, want 50 to 170"
    if not page.canonical.startswith("https://"):
        yield "no canonical link"
    if page.headings != 1:
        yield f"{page.headings} h1 headings, want 1"


def main():
    site = pathlib.Path(__file__).resolve().parent.parent / "site"
    pages = [site / "index.html", *sorted((site / "stories").glob("*.html")), *sorted((site / "docs").rglob("*.html"))]
    found = [f"{p.relative_to(site.parent).as_posix()}: {m}" for p in pages for m in problems(p)]
    for name in ("sitemap.xml", "sitemap-docs.xml"):
        if not (site / name).is_file():
            found.append(f"site/{name} is missing")
    print("\n".join(found) or f"{len(pages)} pages pass")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
