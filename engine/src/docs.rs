//! Offline documentation. Five sources, none of them the internet: the built-in
//! error guide, the compiler's own manual, `go doc`, the packed language manuals, and any
//! folder the user adds.

use crate::index::clip;
use crate::proc::{app_dir, run, which};
use anyhow::{bail, Result};
use rayon::prelude::*;
use regex::Regex;
use serde::Serialize;
use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;
use std::time::Duration;

#[derive(Serialize, Clone, Debug)]
pub struct Doc { pub title: String, pub source: String, pub body: String }

struct Entry { keys: Vec<String>, lang: String, title: String, body: String }
static GUIDE: LazyLock<Vec<Entry>> = LazyLock::new(|| include_str!("../../knowledge/errors.md").split("\n## ").skip(1).filter_map(|s| {
    let (head, body) = s.split_once('\n')?;
    let mut p = head.split(" | ");
    Some(Entry { keys: p.next()?.split("; ").map(|k| k.trim().to_lowercase()).collect(), lang: p.next()?.into(), title: p.next()?.into(), body: body.trim().into() })
}).collect());

fn related(a: &str, b: &str) -> bool {
    let family = |l: &str| match l { "c" | "cpp" => 1, "javascript" | "jsx" | "typescript" | "tsx" | "react" => 2, "rust" => 3, "go" => 4, "python" => 5, "java" => 6, _ => 0 };
    a == b || (family(a) != 0 && family(a) == family(b))
}

/// Guide entries whose key appears in the error text, best match first.
pub fn guide(text: &str, lang: Option<&str>) -> Vec<Doc> {
    let low = text.to_lowercase();
    let mut v: Vec<(usize, &Entry)> = GUIDE.iter().filter_map(|e| {
        let k = e.keys.iter().filter(|k| low.contains(k.as_str())).map(|k| k.len()).max()?;
        if let Some(l) = lang { if e.lang != "git" && !related(&e.lang, l) { return None; } }
        Some((k + if lang == Some(e.lang.as_str()) { 3 } else { 0 }, e))
    }).collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.0));
    v.into_iter().take(3).map(|(_, e)| Doc { title: e.title.clone(), source: format!("Fenvyr guide ({})", e.lang), body: e.body.clone() }).collect()
}

/// Everything known about an error or a name such as `E0382` or `fmt.Println`.
pub fn lookup(query: &str, lang: Option<&str>) -> Vec<Doc> { find(query, lang, true) }

/// The same for a question about the user's own code. "What does the light function do?" is
/// not about CSS, so the manuals are read only if a short question names a language.
pub fn beside_code(query: &str, lang: Option<&str>) -> Vec<Doc> { find(query, lang, names_a_language(query)) }

/// For one line of code: a word such as `css` in it is no question about CSS.
pub fn for_line(line: &str, lang: Option<&str>) -> Vec<Doc> { find(line, lang, false) }

fn names_a_language(query: &str) -> bool {
    // The ending of a file name, as in b.js:2, names no language.
    let low = query.to_lowercase().replace("c++", "cpp").replace("node.js", "nodejs");
    let low = low.split_whitespace().filter(|w| !w.trim_end_matches(['.', '?', '!', ',']).contains('.')).collect::<Vec<_>>().join(" ");
    let w: Vec<String> = low.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(Into::into).collect();
    // "go" is an everyday word, so it needs a word before it that makes it the language.
    let go = w.windows(2).any(|p| p[1] == "go" && matches!(p[0].as_str(), "in" | "a" | "of" | "with"));
    w.len() <= 14 && w.iter().any(|t| if t == "go" { go } else { meant(std::slice::from_ref(t), None).is_some() })
}

fn find(query: &str, lang: Option<&str>, manuals: bool) -> Vec<Doc> {
    static CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bE\d{4}\b").unwrap());
    static GO: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(?:[a-z]\w*/)*[a-z]\w*(?:\.[A-Z]\w*){1,2}$").unwrap());
    let mut out = guide(query, lang);
    if let (Some(c), Some(exe)) = (CODE.find(query), which("rustc")) {
        if let Ok(o) = run(Command::new(exe).args(["--explain", c.as_str()]), Path::new("."), None, Duration::from_secs(20)) {
            if o.ok { out.push(Doc { title: format!("{}: the Rust compiler's explanation", c.as_str()), source: "rustc --explain".into(), body: o.stdout.trim().into() }); }
        }
    }
    let q = query.trim().trim_end_matches("()");
    if GO.is_match(q) && lang.is_none_or(|l| l == "go") {
        if let Some(exe) = which("go") {
            if let Ok(o) = run(Command::new(exe).args(["doc", q]).env("GOTOOLCHAIN", "local").env("GOPROXY", "off"), &std::env::temp_dir(), None, Duration::from_secs(20)) {
                if o.ok { out.push(Doc { title: q.into(), source: "go doc".into(), body: o.stdout.trim().into() }); }
            }
        }
    }
    out.extend(user_docs(query, lang, 3, manuals));
    out
}

/// The manuals that came with the program, next to it in docs/manuals.pack.
fn shipped() -> Option<std::path::PathBuf> { Some(std::env::current_exe().ok()?.canonicalize().ok()?.parent()?.join("docs").join("manuals.pack")).filter(|p| p.is_file()) }

pub fn docs_dir() -> std::path::PathBuf { app_dir().join("docs") }

/// Copies Markdown and text files into the offline library.
pub fn add(path: &Path) -> Result<usize> {
    if !path.exists() { bail!("{} does not exist", path.display()); }
    let base = path.parent().unwrap_or(path);
    let mut n = 0;
    for e in ignore::WalkBuilder::new(path).build().flatten().filter(|e| e.file_type().is_some_and(|t| t.is_file())) {
        if !matches!(e.path().extension().and_then(|x| x.to_str()), Some("md" | "mdx" | "txt" | "rst")) { continue; }
        let to = docs_dir().join(e.path().strip_prefix(base)?);
        std::fs::create_dir_all(to.parent().unwrap())?;
        std::fs::copy(e.path(), to)?;
        n += 1;
    }
    if n == 0 { bail!("no .md, .txt or .rst files found in {}", path.display()); }
    Ok(n)
}

/// The folders of docs/languages.
const MANUALS: &[&str] = &["browser", "cpp", "css", "go", "html", "java", "javascript", "nodejs", "python", "react", "rust", "typescript"];

/// The language a question is about: its own words win over the open file.
fn meant<'a>(terms: &[String], lang: Option<&'a str>) -> Option<&'a str> {
    terms.iter().find_map(|t| Some(match t.as_str() {
        "python" => "python", "rust" => "rust", "go" | "golang" => "go", "java" => "java", "javascript" | "js" => "javascript",
        "typescript" | "ts" => "typescript", "cpp" => "cpp", "react" => "react", "css" => "css", "html" => "html", "node" | "nodejs" => "nodejs", _ => return None,
    })).or(lang.map(|l| match l { "c" => "cpp", "jsx" | "tsx" => "react", l => l }))
}

/// "loops" and "loop" are the same word here, and so are "dictionaries" and "dictionary".
fn stem(w: &str) -> String {
    if let Some(y) = w.strip_suffix("ies").filter(|y| y.len() > 2) { return format!("{y}y"); }
    if w.len() > 3 && !w.ends_with("ss") { w.strip_suffix('s').unwrap_or(w).into() } else { w.into() }
}

/// Manuals often use another word than people do.
fn same(term: &str) -> &'static [&'static str] {
    match term { "vec" => &["vector"], "loop" => &["statement", "expression", "iteration", "while", "for"], "dictionary" | "dict" => &["dict", "dictionary"], "list" => &["array"], "array" => &["list", "slice"], "string" => &["str", "text"],
        "function" => &["fn", "func", "def"], "error" => &["exception", "panic"], "exception" => &["error"], "conditional" => &["if"], "file" => &["path", "fs"], "read" | "open" => &["reading", "open"], "write" => &["writing"], "thread" => &["concurrency", "goroutine"], _ => &[] }
}

/// How often a word occurs. Short words must stand alone, or "for" is found in "before".
fn count(low: &str, term: &str) -> usize {
    let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric() && c != '_');
    low.match_indices(term).take(400).filter(|(i, _)| term.len() > 4 || edge(low[..*i].chars().next_back()) && edge(low[i + term.len()..].trim_start_matches('s').chars().next())).take(40).count()
}

/// How well one part of a page answers the question. None if it is about something else.
fn score(name: &str, title: &str, lead: bool, low: &str, terms: &[String], lang: Option<&str>) -> Option<f32> {
    let counts: Vec<usize> = terms.iter().map(|t| count(low, t)).collect();
    let hit = counts.iter().filter(|c| **c > 0).count();
    if hit == 0 || hit * 2 < terms.len() { return None; }
    let title = title.to_lowercase();
    let last = title.rsplit(": ").next().unwrap_or("");
    let split = |t: &str| -> Vec<String> { t.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|w| !w.is_empty()).map(stem).collect() };
    let (all, own) = (split(&title), split(last));
    // The heading itself says more than the title of the page it is on.
    let named: f32 = terms.iter().map(|t| if own.contains(t) { 1.0 } else if own.iter().any(|w| same(t).contains(&w.as_str())) { 0.7 } else if all.contains(t) { 0.5 } else { 0.0 }).sum();
    // "read file" is also the heading readFile.
    let joined = terms.concat();
    let named = if terms.len() > 1 && own.iter().any(|w| *w == joined) { terms.len() as f32 } else { named };
    let own: Vec<_> = own.iter().filter(|w| !matches!(w.as_str(), "a" | "an" | "the" | "of" | "to" | "with" | "and" | "in")).collect();
    let exact = (named / own.len().max(1) as f32).min(1.0);
    let mut path = name.split('/');
    let top = path.next().unwrap_or("");
    let place = match lang { Some(l) if l == top => 3.0, Some(l) if related(l, top) => 1.0, Some(l) if l == "nodejs" && top == "javascript" => 0.0, Some(_) if MANUALS.contains(&top) => return None, _ => 0.0 };
    // To learn something, the tutorial and the language reference come before the special parts.
    let kind = match path.next().unwrap_or("") {
        "tutorial" | "book" | "examples" | "guide" | "statements" | "handbook-v2" | "learn" | "specification" => 2.0, "reference" | "operators" | "guidelines" | "effective-go" => 1.5,
        "c-api" | "compiler" | "clang" | "extending" => -2.0, "errors" | "checks" | "mistakes" | "rules" | "faq" | "howto" => -0.5, _ => 0.5,
    };
    let often: f32 = counts.iter().map(|c| (1.0 + *c as f32).ln().min(2.5)).sum::<f32>() / terms.len() as f32;
    // The start of a page on the subject comes before a part of one. Long pages are kept in
    // several files, and those have the name of the whole page in front of a ": ".
    let start = if lead && named > 0.0 { 1.5 } else { 0.0 };
    Some(start + hit as f32 / terms.len() as f32 * 3.0 + named * 2.0 + exact * 3.0 + often + place + kind)
}

/// The parts of a page. A "#" inside a code block is a comment and not a heading.
fn sections(page: &str) -> Vec<&str> {
    let (mut out, mut from, mut at, mut fence) = (vec![], 0, 0, false);
    for l in page.split_inclusive('\n') {
        if l.trim_start().starts_with("```") { fence = !fence; }
        else if !fence && l.starts_with('#') && at > from { out.push(&page[from..at]); from = at; }
        at += l.len();
    }
    out.push(&page[from..]);
    out
}

fn user_docs(query: &str, lang: Option<&str>, limit: usize, manuals: bool) -> Vec<Doc> {
    let mut terms: Vec<String> = vec![];
    let query = query.to_lowercase().replace("c++", "cpp");
    for w in query.split(|c: char| !c.is_alphanumeric() && c != '_') {
        let small = matches!(w, "how" | "the" | "what" | "does" | "why" | "and" | "with" | "are" | "can" | "for" | "this" | "that" | "you" | "use" | "work" | "do" | "is" | "in" | "to" | "an" | "of" | "it" | "my" | "on" | "or" | "be" | "as" | "at" | "by");
        // "for loop" asks for the word itself, "loop for a list" does not.
        if w.len() > 1 && (!small || w == "for" && (query.contains("for loop") || query.contains("for statement"))) && !terms.iter().any(|t| t == w) { terms.push(stem(w)); }
    }
    if terms.is_empty() { return vec![]; }
    let lang = meant(&terms, lang);
    if terms.len() > 1 { terms.retain(|t| meant(std::slice::from_ref(t), None).is_none()); }
    if terms.is_empty() { return vec![]; }
    let own = ignore::WalkBuilder::new(docs_dir()).build().flatten().filter(|e| e.file_type().is_some_and(|t| t.is_file())).map(|e| e.into_path());
    let files: Vec<_> = shipped().filter(|_| manuals).into_iter().chain(own).collect();
    let mut best: Vec<(f32, Doc)> = files.par_iter().flat_map_iter(|e| {
        let Ok(text) = std::fs::read_to_string(e) else { return vec![] };
        let name = e.strip_prefix(docs_dir()).unwrap_or(e).to_string_lossy().replace('\\', "/");
        // A pack holds many pages: a mark, the page's name, then the page.
        let pages: Vec<(&str, &str)> = if name.ends_with(".pack") { text.split('\u{1e}').filter_map(|p| p.split_once('\n')).collect() } else { vec![(name.as_str(), text.as_str())] };
        pages.into_par_iter().flat_map_iter(|(name, page)| {
            let main = page.lines().next().unwrap_or("").trim_start_matches('#').trim();
            sections(page).into_iter().filter_map(|sec| {
                let head = sec.lines().next().unwrap_or("").trim_start_matches('#').trim();
                let title = if head == main || name.contains('.') { head.to_string() } else { format!("{main}: {head}") };
                Some((score(name, &title, head == main && !main.contains(": "), &sec.to_lowercase(), &terms, lang)?, Doc { title: clip(&title), source: name.into(), body: sec.trim().chars().take(1800).collect() }))
            }).collect::<Vec<_>>()
        }).collect::<Vec<_>>()
    }).collect();
    best.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.source.cmp(&b.1.source)));
    // One part from each page, so that the answers differ.
    let mut seen = std::collections::HashSet::new();
    best.into_iter().filter(|b| seen.insert(b.1.source.clone())).take(limit).map(|b| b.1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn guide_matches_the_right_language() {
        assert!(guide("error[E0382]: borrow of moved value: `s`", Some("rust"))[0].title.contains("moved"));
        assert!(guide("runtime error: index out of range [5]", Some("go"))[0].title.contains("slice"));
        assert!(guide("Too many re-renders.", Some("tsx"))[0].source.contains("react"));
        assert!(guide("undefined: foo", Some("python")).is_empty());
    }
    #[test] fn a_comment_in_code_is_no_heading() {
        assert_eq!(sections("# Loops\nText\n```python\n# not a heading\nx = 1\n```\n## While\nMore\n").len(), 2);
    }
    #[test] fn the_right_page_comes_first() {
        let ask = |q: &[&str], lang, name, title: &str, text: &str| score(name, title, false, &text.to_lowercase(), &q.iter().map(|w| stem(w)).collect::<Vec<_>>(), lang);
        let loops = ask(&["for", "loop"], Some("python"), "python/tutorial/controlflow/for-statements", "More Control Flow Tools: for Statements", "The for statement in Python loops over a list");
        let events = ask(&["for", "loop"], Some("python"), "python/library/asyncio-eventloop", "Event loop: Examples", "Run the event loop and wait for it");
        assert!(loops > events);
        let flex = |title, lead| score("css/guides/x", title, lead, "flexbox", &["flexbox".to_string()], Some("css"));
        assert!(flex("Basic concepts of flexbox", true) > flex("Grid layout: Grid and flexbox", false));
        assert!(ask(&["read", "file"], Some("nodejs"), "nodejs/fs/x", "File system: readFile", "read a file") > ask(&["read", "file"], Some("nodejs"), "nodejs/cli/x", "Options: `--allow-fs-read`", "read a file"));
        assert_eq!(ask(&["zebra"], None, "python/tutorial/x", "Lists", "nothing about it"), None);
        assert_eq!(ask(&["for", "loop"], Some("python"), "go/tutorial/loops", "For loops", "a for loop"), None);
        assert_eq!(count("before the loop, for x", "for"), 1);
        assert_eq!((stem("dictionaries").as_str(), stem("class").as_str()), ("dictionary", "class"));
    }
    #[test] fn the_manuals_stay_out_of_questions_about_code() {
        for q in ["What does the light function do?", "Where does the program go next?", "error[E0594]: cannot assign to `self.lit`", "b.js:2:22", "Why does src/main.go fail?"] { assert!(!names_a_language(q), "{q}"); }
        for q in ["How do closures work in Rust?", "python for loop", "How do I read a file in Go?", "What is a c++ reference?", "How do I read a file in Node.js?"] { assert!(names_a_language(q), "{q}"); }
    }
    #[test] fn every_entry_is_complete() {
        assert!(GUIDE.len() > 60);
        for e in GUIDE.iter() { assert!(!e.body.is_empty() && e.keys.iter().all(|k| k.len() > 2), "{}", e.title); }
    }
}
