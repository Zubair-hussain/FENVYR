//! Offline documentation. Four sources, none of them the internet: the built-in
//! error guide, the compiler's own manual, `go doc`, and any folder the user adds.

use crate::index::{clip, words};
use crate::proc::{app_dir, run, which};
use anyhow::{bail, Result};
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
pub fn lookup(query: &str, lang: Option<&str>) -> Vec<Doc> {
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
    out.extend(user_docs(query, 3));
    out
}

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

fn user_docs(query: &str, limit: usize) -> Vec<Doc> {
    let mut terms: Vec<String> = vec![];
    words(query.as_bytes(), true, |w| if w.len() > 2 && !terms.iter().any(|t| t == w) { terms.push(w.into()) });
    if terms.is_empty() || !docs_dir().is_dir() { return vec![]; }
    let mut best: Vec<(f32, Doc)> = vec![];
    for e in ignore::WalkBuilder::new(docs_dir()).build().flatten().filter(|e| e.file_type().is_some_and(|t| t.is_file())) {
        let Ok(text) = std::fs::read_to_string(e.path()) else { continue };
        let name = e.path().strip_prefix(docs_dir()).unwrap_or(e.path()).to_string_lossy().replace('\\', "/");
        for sec in text.split("\n#") {
            let low = sec.to_lowercase();
            let hit = terms.iter().filter(|t| low.contains(t.as_str())).count();
            if hit * 2 < terms.len().max(2) { continue; }
            let title = sec.lines().next().unwrap_or("").trim_start_matches('#').trim();
            let in_title = terms.iter().filter(|t| title.to_lowercase().contains(t.as_str())).count();
            let score = hit as f32 + in_title as f32 * 2.0 - (sec.len() as f32 / 8000.0).min(1.0);
            best.push((score, Doc { title: clip(title), source: name.clone(), body: sec.chars().take(1800).collect() }));
        }
    }
    best.sort_by(|a, b| b.0.total_cmp(&a.0));
    best.into_iter().take(limit).map(|b| b.1).collect()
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
    #[test] fn every_entry_is_complete() {
        assert!(GUIDE.len() > 60);
        for e in GUIDE.iter() { assert!(!e.body.is_empty() && e.keys.iter().all(|k| k.len() > 2), "{}", e.title); }
    }
}
