//! Project index: which words appear in which files, and where symbols live.
//!
//! Each file keeps a compact list of (term, count) pairs. The inverted lists
//! used for ranking are rebuilt from those in memory, so a changed file can be
//! replaced on its own without touching the rest of the index.

use crate::lang::{lex, Lang};
use anyhow::{Context, Result};
use rayon::prelude::*;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, RwLock};
use std::time::UNIX_EPOCH;

const VERSION: u32 = 2;
const MAX_FILE: u64 = 2 * 1024 * 1024;
const MAX_TERM: usize = 96;
const SKIP_DIRS: &[&str] = &["node_modules", "target", "__pycache__", ".git", ".fenvyr", ".venv", "venv", "dist", ".next", "vendor"];

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct FileRec {
    pub path: String,
    pub lang: Lang,
    pub size: u64,
    pub mtime: u64,
    pub lines: u32,
    /// Holds a word too long to index, so searches must always open this file.
    pub long_words: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Symbol { pub name: String, pub kind: String, pub file: u32, pub line: u32 }

#[derive(Serialize, Deserialize, Default)]
pub struct Index {
    version: u32,
    pub files: Vec<FileRec>,
    terms: Vec<String>,
    fwd: Vec<Vec<u8>>,
    pub symbols: Vec<Symbol>,
    pub skipped: u32,
    #[serde(skip)] postings: Postings,
}

#[derive(Default)]
struct Postings { offsets: Vec<u32>, entries: Vec<(u32, u16)>, by_name: HashMap<String, u32>, avg_len: f32, lens: Vec<u32>, symbols: HashMap<String, Vec<u32>> }

#[derive(Serialize, Debug, Clone)]
pub struct Stats { pub files: usize, pub lines: u64, pub bytes: u64, pub symbols: usize, pub terms: usize, pub skipped: u32, pub updated: usize, pub removed: usize, pub languages: Vec<(String, u64)> }

#[derive(Serialize, Debug, Clone)]
pub struct Hit { pub file: String, pub line: u32, pub text: String, pub score: f32 }

// ---------------------------------------------------------------- vocabulary

/// Words are interned from many threads at once; sharding keeps them from
/// queuing on a single lock.
struct Vocab { shards: Vec<RwLock<HashMap<Box<str>, u32>>>, next: std::sync::atomic::AtomicU32 }

impl Vocab {
    fn new(existing: Vec<String>) -> Self {
        let v = Vocab { shards: (0..64).map(|_| RwLock::default()).collect(), next: (existing.len() as u32).into() };
        for (i, t) in existing.into_iter().enumerate() {
            v.shards[shard(&t)].write().unwrap().insert(t.into(), i as u32);
        }
        v
    }
    fn id(&self, t: &str) -> u32 {
        let s = &self.shards[shard(t)];
        if let Some(&id) = s.read().unwrap().get(t) { return id; }
        *s.write().unwrap().entry(t.into()).or_insert_with(|| self.next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
    }
    fn into_terms(self) -> Vec<String> {
        let mut out = vec![String::new(); self.next.into_inner() as usize];
        for s in self.shards { for (t, id) in s.into_inner().unwrap() { out[id as usize] = t.into(); } }
        out
    }
}
fn shard(t: &str) -> usize {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    t.hash(&mut h);
    h.finish() as usize % 64
}

/// Calls `f` with every identifier-like word, lowercased, plus the parts of
/// compound names: `parseHttpHeader` also yields `parse`, `http`, `header`.
pub fn words(src: &[u8], parts: bool, mut f: impl FnMut(&str)) -> bool {
    let is_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let (mut i, mut long, mut buf) = (0, false, String::new());
    while i < src.len() {
        if !is_word(src[i]) { i += 1; continue; }
        let s = i;
        while i < src.len() && is_word(src[i]) { i += 1; }
        let w = &src[s..i];
        if w.len() > MAX_TERM { long = true; continue; }
        if w.len() < 2 { continue; }
        buf.clear();
        buf.extend(w.iter().map(|b| b.to_ascii_lowercase() as char));
        f(&buf);
        if !parts { continue; }
        let mut p = 0;
        for j in 1..=w.len() {
            let cut = j == w.len() || w[j] == b'_' || w[j - 1] == b'_' || (w[j].is_ascii_uppercase() && w[j - 1].is_ascii_lowercase());
            if cut {
                if j - p >= 3 && j - p < w.len() && w[p] != b'_' { f(&buf[p..j]); }
                p = j;
            }
        }
    }
    long
}

fn put(out: &mut Vec<u8>, mut v: u32) { while v >= 128 { out.push(v as u8 | 128); v >>= 7; } out.push(v as u8); }
fn get(b: &[u8], i: &mut usize) -> Option<u32> {
    let (mut v, mut s) = (0u32, 0);
    loop { let x = *b.get(*i)?; *i += 1; v |= ((x & 127) as u32).checked_shl(s)?; if x < 128 { return Some(v); } s += 7; }
}
fn decode(b: &[u8]) -> impl Iterator<Item = (u32, u16)> + '_ {
    let (mut i, mut id) = (0, 0u32);
    std::iter::from_fn(move || { id = id.wrapping_add(get(b, &mut i)?); Some((id, get(b, &mut i)? as u16)) })
}

// ------------------------------------------------------------------- symbols

struct SymRule { langs: &'static [Lang], kind: &'static str, re: Regex }
static SYMBOLS: LazyLock<Vec<SymRule>> = LazyLock::new(|| {
    use Lang::*;
    const JS: &[Lang] = &[JavaScript, Jsx, TypeScript, Tsx];
    let r = |langs, kind, re: &str| SymRule { langs, kind, re: Regex::new(&format!("(?m){re}")).unwrap() };
    vec![
        r(&[Rust], "function", r#"^[ \t]*(?:pub(?:\([^)]*\))?\s+)?(?:default\s+)?(?:const\s+)?(?:async\s+)?(?:unsafe\s+)?(?:extern\s+)?fn\s+(\w+)"#),
        r(&[Rust], "type", r"^[ \t]*(?:pub(?:\([^)]*\))?\s+)?(?:struct|enum|trait|union|type|mod)\s+(\w+)"),
        r(&[Go], "function", r"^func\s+(?:\([^)]*\)\s*)?(\w+)"),
        r(&[Go], "type", r"^type\s+(\w+)"),
        r(JS, "function", r"^[ \t]*(?:export\s+)?(?:default\s+)?(?:async\s+)?function\s*\*?\s*(\w+)"),
        r(JS, "function", r"^[ \t]*(?:export\s+)?(?:const|let|var)\s+(\w+)\s*(?::[^=\n]+)?=\s*(?:async\s*)?(?:function\b|\([^)\n]*\)\s*(?::[^=\n]+)?=>|\w+\s*=>)"),
        r(JS, "type", r"^[ \t]*(?:export\s+)?(?:default\s+)?(?:abstract\s+)?(?:class|interface|enum|type)\s+(\w+)"),
        r(&[Python], "function", r"^[ \t]*(?:async\s+)?def\s+(\w+)"),
        r(&[Python, Ruby], "type", r"^[ \t]*class\s+(\w+)"),
        r(&[Ruby], "function", r"^[ \t]*def\s+(?:self\.)?(\w+)"),
        r(&[C, Cpp], "function", r"^(?:[A-Za-z_][\w:<>,*& \t]*[\s*&])(?:\w+::)*(~?\w+)\s*\([^;{}]*\)\s*(?:const\s*)?(?:noexcept\s*)?(?:override\s*)?\{"),
        r(&[C, Cpp], "type", r"^[ \t]*(?:typedef\s+)?(?:struct|class|enum(?:\s+class)?|union|namespace)\s+(\w+)[^;()]*\{"),
        r(&[C, Cpp], "macro", r"^[ \t]*#[ \t]*define\s+(\w+)"),
        r(&[Java, CSharp, Kotlin, Swift, Php], "type", r"^[ \t]*(?:(?:public|private|protected|internal|abstract|final|static|sealed|data|open|partial)\s+)*(?:class|interface|enum|record|struct|object|protocol|trait)\s+(\w+)"),
        r(&[Java, CSharp], "function", r"^[ \t]+(?:(?:public|private|protected|internal|static|final|abstract|virtual|override|async|synchronized)\s+)+[\w<>\[\],.? ]+\s+(\w+)\s*\([^;{}]*\)[^;{}]*\{"),
        r(&[Kotlin, Swift, Php], "function", r"^[ \t]*(?:(?:public|private|protected|internal|static|final|override|open|suspend|mutating)\s+)*(?:fun|func|function)\s+(?:\w+\.)?(\w+)"),
        r(&[Shell], "function", r"^(?:function\s+)?(\w+)\s*\(\)\s*\{"),
    ]
});

pub fn symbols_of(src: &[u8], lang: Lang) -> Vec<(String, &'static str, u32)> {
    if !SYMBOLS.iter().any(|r| r.langs.contains(&lang)) { return vec![]; }
    let code = lex(src, lang).names(src);
    let mut out = vec![];
    for r in SYMBOLS.iter().filter(|r| r.langs.contains(&lang)) {
        let (mut at, mut line) = (0, 1u32);
        for c in r.re.captures_iter(&code) {
            let m = c.get(1).unwrap();
            if matches!(m.as_str(), "if" | "for" | "while" | "switch" | "return" | "catch" | "else") { continue; }
            line += code.as_bytes()[at..m.start()].iter().filter(|&&b| b == b'\n').count() as u32;
            at = m.start();
            out.push((m.as_str().to_string(), r.kind, line));
        }
    }
    out.sort_by_key(|s| s.2);
    out
}

// --------------------------------------------------------------------- build

pub fn index_path(root: &Path) -> PathBuf { root.join(".fenvyr").join("index.bin") }

/// Creates `.fenvyr/` with a .gitignore, so the index is never committed.
pub fn state_dir(root: &Path) -> Result<PathBuf> {
    let d = root.join(".fenvyr");
    std::fs::create_dir_all(&d).with_context(|| format!("cannot create {}", d.display()))?;
    let gi = d.join(".gitignore");
    if !gi.exists() { std::fs::write(gi, "*\n")?; }
    Ok(d)
}

struct Found { path: String, lang: Lang, size: u64, mtime: u64 }

fn walk(root: &Path) -> (Vec<Found>, u32) {
    let (tx, rx) = std::sync::mpsc::channel();
    let skipped = std::sync::atomic::AtomicU32::new(0);
    ignore::WalkBuilder::new(root)
        .require_git(false)
        .filter_entry(|e| !(e.depth() > 0 && e.file_type().is_some_and(|t| t.is_dir()) && e.file_name().to_str().is_some_and(|n| SKIP_DIRS.contains(&n))))
        .threads(rayon::current_num_threads())
        .build_parallel()
        .run(|| {
            let (tx, skipped) = (tx.clone(), &skipped);
            Box::new(move |e| {
                let Ok(e) = e else { return ignore::WalkState::Continue };
                if !e.file_type().is_some_and(|t| t.is_file()) { return ignore::WalkState::Continue; }
                let rel = e.path().strip_prefix(root).unwrap_or(e.path()).to_string_lossy().replace('\\', "/");
                if let (Some(lang), Ok(md)) = (Lang::from_path(&rel), e.metadata()) {
                    if md.len() > MAX_FILE { skipped.fetch_add(1, std::sync::atomic::Ordering::Relaxed); return ignore::WalkState::Continue; }
                    let mtime = md.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos() as u64);
                    let _ = tx.send(Found { path: rel, lang, size: md.len(), mtime });
                }
                ignore::WalkState::Continue
            })
        });
    drop(tx);
    let mut v: Vec<_> = rx.into_iter().collect();
    v.sort_by(|a, b| a.path.cmp(&b.path));
    (v, skipped.into_inner())
}

impl Index {
    pub fn load(root: &Path) -> Option<Index> {
        let bytes = std::fs::read(index_path(root)).ok()?;
        let mut ix: Index = postcard::from_bytes(&bytes).ok()?;
        if ix.version != VERSION || ix.fwd.len() != ix.files.len() { return None; }
        ix.build_postings();
        Some(ix)
    }

    /// Brings the index up to date. Only new and changed files are read.
    pub fn refresh(root: &Path, old: Option<Index>, progress: &(dyn Fn(usize, usize) + Sync)) -> Result<(Index, Stats)> {
        let mut old = old.or_else(|| Index::load(root)).unwrap_or_default();
        let (found, skipped) = walk(root);
        let old_pos: HashMap<String, usize> = old.files.iter().enumerate().map(|(i, f)| (f.path.clone(), i)).collect();
        let mut old_syms: HashMap<u32, Vec<Symbol>> = HashMap::new();
        for s in std::mem::take(&mut old.symbols) { old_syms.entry(s.file).or_default().push(s); }
        let kept = found.iter().filter(|f| old_pos.contains_key(&f.path)).count();
        let removed = old.files.len() - kept;
        let vocab = Vocab::new(std::mem::take(&mut old.terms));
        let done = std::sync::atomic::AtomicUsize::new(0);
        let total = found.len();

        type Built = (FileRec, Vec<u8>, Vec<Symbol>, bool);
        let built: Vec<Option<Built>> = found.into_par_iter().map(|f| {
            let d = done.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if d % 2048 == 0 { progress(d, total); }
            if let Some(&i) = old_pos.get(&f.path) {
                let o = &old.files[i];
                if o.size == f.size && o.mtime == f.mtime {
                    return Some((o.clone(), old.fwd[i].clone(), old_syms.get(&(i as u32)).cloned().unwrap_or_default(), false));
                }
            }
            let src = std::fs::read(root.join(&f.path)).ok()?;
            if src[..src.len().min(8192)].contains(&0) { return None; }
            let mut counts: HashMap<u32, u16> = HashMap::new();
            let long_words = words(&src, true, |w| { let c = counts.entry(vocab.id(w)).or_default(); *c = c.saturating_add(1); });
            let mut list: Vec<_> = counts.into_iter().collect();
            list.sort_unstable();
            let (mut enc, mut prev) = (Vec::with_capacity(list.len() * 3), 0);
            for (id, c) in list { put(&mut enc, id - prev); put(&mut enc, c as u32); prev = id; }
            let syms = symbols_of(&src, f.lang).into_iter().map(|(name, kind, line)| Symbol { name, kind: kind.into(), file: 0, line }).collect();
            let lines = src.iter().filter(|&&b| b == b'\n').count() as u32 + (src.last().is_some_and(|&b| b != b'\n')) as u32;
            Some((FileRec { path: f.path, lang: f.lang, size: f.size, mtime: f.mtime, lines, long_words }, enc, syms, true))
        }).collect();

        let mut ix = Index { version: VERSION, skipped, ..Default::default() };
        let mut updated = 0;
        for (rec, enc, syms, fresh) in built.into_iter().flatten() {
            let id = ix.files.len() as u32;
            updated += fresh as usize;
            ix.files.push(rec);
            ix.fwd.push(enc);
            ix.symbols.extend(syms.into_iter().map(|s| Symbol { file: id, ..s }));
        }
        ix.terms = vocab.into_terms();
        ix.build_postings();
        if updated > 0 || removed > 0 || !index_path(root).exists() { ix.save(root)?; }
        let stats = ix.stats(updated, removed);
        Ok((ix, stats))
    }

    fn save(&self, root: &Path) -> Result<()> {
        let dir = state_dir(root)?;
        let tmp = dir.join(format!("index.{}.tmp", std::process::id()));
        std::fs::write(&tmp, postcard::to_stdvec(self)?).context("cannot write the index (is the disk full?)")?;
        std::fs::rename(&tmp, index_path(root))?;
        Ok(())
    }

    fn build_postings(&mut self) {
        let mut offsets = vec![0u32; self.terms.len() + 1];
        for f in &self.fwd { for (t, _) in decode(f) { if let Some(o) = offsets.get_mut(t as usize + 1) { *o += 1; } } }
        for i in 1..offsets.len() { offsets[i] += offsets[i - 1]; }
        let mut next = offsets.clone();
        let mut entries = vec![(0u32, 0u16); *offsets.last().unwrap_or(&0) as usize];
        let mut lens = Vec::with_capacity(self.fwd.len());
        for (i, f) in self.fwd.iter().enumerate() {
            let mut len = 0;
            for (t, c) in decode(f) {
                if (t as usize) < self.terms.len() { entries[next[t as usize] as usize] = (i as u32, c); next[t as usize] += 1; len += c as u32; }
            }
            lens.push(len);
        }
        let mut symbols: HashMap<String, Vec<u32>> = HashMap::new();
        for (i, s) in self.symbols.iter().enumerate() { symbols.entry(s.name.to_lowercase()).or_default().push(i as u32); }
        self.postings = Postings {
            avg_len: lens.iter().map(|&l| l as f64).sum::<f64>() as f32 / lens.len().max(1) as f32,
            by_name: self.terms.iter().enumerate().map(|(i, t)| (t.clone(), i as u32)).collect(),
            offsets, entries, lens, symbols,
        };
    }

    pub fn stats(&self, updated: usize, removed: usize) -> Stats {
        let mut by: HashMap<&str, u64> = HashMap::new();
        for f in &self.files { *by.entry(f.lang.name()).or_default() += f.lines as u64; }
        let mut languages: Vec<_> = by.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        languages.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        Stats { files: self.files.len(), lines: self.files.iter().map(|f| f.lines as u64).sum(), bytes: self.files.iter().map(|f| f.size).sum(),
            symbols: self.symbols.len(), terms: self.terms.len(), skipped: self.skipped, updated, removed, languages }
    }

    fn posting(&self, id: u32) -> &[(u32, u16)] {
        let p = &self.postings;
        &p.entries[p.offsets[id as usize] as usize..p.offsets[id as usize + 1] as usize]
    }

    // --------------------------------------------------------------- queries

    /// Ranked search: the best line of each of the best-matching files.
    pub fn search(&self, root: &Path, query: &str, limit: usize) -> Vec<Hit> {
        let mut terms: Vec<String> = vec![];
        words(query.as_bytes(), true, |w| if !STOP.contains(&w) && !terms.iter().any(|t| t == w) { terms.push(w.to_string()) });
        let n = self.files.len() as f32;
        let mut scores: HashMap<u32, f32> = HashMap::new();
        for t in &terms {
            let Some(&id) = self.postings.by_name.get(t) else { continue };
            let list = self.posting(id);
            let idf = (1.0 + (n - list.len() as f32 + 0.5) / (list.len() as f32 + 0.5)).ln();
            for &(f, c) in list {
                let c = c as f32;
                let norm = 0.25 + 0.75 * self.postings.lens[f as usize] as f32 / self.postings.avg_len.max(1.0);
                *scores.entry(f).or_default() += idf * c * 2.2 / (c + 1.2 * norm);
            }
            // A file that defines the word matters more than one that mentions it.
            for &s in self.postings.symbols.get(t).into_iter().flatten().take(200) {
                *scores.entry(self.symbols[s as usize].file).or_default() += idf * 2.0;
            }
        }
        for (f, s) in scores.iter_mut() { if !self.files[*f as usize].lang.is_code() { *s *= 0.6; } }
        let mut top: Vec<_> = scores.into_iter().collect();
        top.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        top.truncate(limit);
        top.par_iter().filter_map(|&(f, score)| {
            let path = &self.files[f as usize].path;
            let text = read_text(&root.join(path)).ok()?;
            let (mut best, mut best_n) = ((1, ""), 0);
            for (i, l) in text.lines().enumerate() {
                let low = l.to_ascii_lowercase();
                let mut hits = terms.iter().filter(|t| low.contains(t.as_str())).count() * 2;
                if hits > 0 && self.defines(f, i as u32 + 1) { hits += 1; }
                if hits > best_n { best = (i + 1, l); best_n = hits; }
            }
            Some(Hit { file: path.clone(), line: best.0 as u32, text: clip(best.1), score })
        }).collect()
    }

    fn defines(&self, file: u32, line: u32) -> bool {
        let i = self.symbols.partition_point(|s| (s.file, s.line) < (file, line));
        self.symbols.get(i).is_some_and(|s| s.file == file && s.line == line)
    }

    /// Exact text or regex search. Text searches use the index to skip files
    /// that cannot match; every reported line is read from disk.
    pub fn find(&self, root: &Path, pattern: &str, is_regex: bool, limit: usize) -> Result<Vec<Hit>> {
        let re = Regex::new(&if is_regex { pattern.to_string() } else { regex::escape(pattern) }).context("that is not a valid regular expression")?;
        let files: Vec<u32> = match (!is_regex).then(|| self.candidates(pattern)).flatten() {
            Some(c) => c,
            None => (0..self.files.len() as u32).collect(),
        };
        let mut out = vec![];
        // In chunks, so a common word in a huge project stops early.
        for chunk in files.chunks(512) {
            let mut hits: Vec<Hit> = chunk.par_iter().flat_map_iter(|&f| {
                let path = &self.files[f as usize].path;
                let text = read_text(&root.join(path)).unwrap_or_default();
                if !re.is_match(&text) { return vec![]; }
                text.lines().enumerate().filter(|(_, l)| re.is_match(l)).take(limit)
                    .map(|(i, l)| Hit { file: path.clone(), line: i as u32 + 1, text: clip(l), score: 1.0 }).collect()
            }).collect();
            out.append(&mut hits);
            if out.len() >= limit { break; }
        }
        out.truncate(limit);
        Ok(out)
    }

    fn candidates(&self, literal: &str) -> Option<Vec<u32>> {
        let mut result: Option<Vec<bool>> = None;
        let mut ws = vec![];
        if words(literal.as_bytes(), false, |w| ws.push(w.to_string())) { return None; }
        for w in ws {
            let mut mark: Vec<bool> = self.files.iter().map(|f| f.long_words).collect();
            let ids: Vec<u32> = self.terms.par_iter().enumerate().filter(|(_, t)| t.contains(&w)).map(|(i, _)| i as u32).collect();
            for id in ids { for &(f, _) in self.posting(id) { mark[f as usize] = true; } }
            result = Some(match result { None => mark, Some(r) => r.iter().zip(&mark).map(|(a, b)| *a && *b).collect() });
        }
        Some(result?.iter().enumerate().filter(|(_, &m)| m).map(|(i, _)| i as u32).collect())
    }

    pub fn symbol(&self, name: &str, limit: usize) -> Vec<(&Symbol, &str)> {
        let ids = self.postings.symbols.get(&name.to_lowercase()).cloned().unwrap_or_default();
        let mut v: Vec<_> = ids.iter().map(|&i| &self.symbols[i as usize]).collect();
        v.sort_by_key(|s| s.name != name);
        v.into_iter().take(limit).map(|s| (s, self.files[s.file as usize].path.as_str())).collect()
    }

    /// The symbol whose body most likely contains this line.
    pub fn enclosing(&self, path: &str, line: u32) -> Option<&Symbol> {
        let f = self.files.binary_search_by(|r| r.path.as_str().cmp(path)).ok()? as u32;
        let i = self.symbols.partition_point(|s| (s.file, s.line) <= (f, line));
        i.checked_sub(1).map(|i| &self.symbols[i]).filter(|s| s.file == f)
    }
}

const STOP: &[&str] = &["the", "is", "in", "of", "to", "and", "or", "for", "how", "does", "do", "what", "where", "which", "this", "that", "it", "an", "are", "we", "with", "when", "why", "on", "by", "be", "can"];

pub fn read_text(p: &Path) -> std::io::Result<String> {
    Ok(String::from_utf8_lossy(&std::fs::read(p)?).into_owned())
}

pub fn clip(l: &str) -> String {
    let t = l.trim();
    if t.chars().count() <= 200 { t.to_string() } else { t.chars().take(200).chain("…".chars()).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn project(files: &[(&str, &str)]) -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        for (p, s) in files { let p = d.path().join(p); std::fs::create_dir_all(p.parent().unwrap()).unwrap(); std::fs::write(p, s).unwrap(); }
        d
    }
    fn build(d: &Path) -> (Index, Stats) { Index::refresh(d, None, &|_, _| {}).unwrap() }

    #[test] fn indexes_searches_and_finds() {
        let d = project(&[
            ("src/http.rs", "pub fn parse_http_header(x: &str) -> u32 {\n    1\n}\n"),
            ("web/App.tsx", "export function LoginForm() {\n  return null\n}\n"),
            ("node_modules/x/a.js", "function parse_http_header(){}"),
            ("lib/a.go", "package a\n\nfunc (s *Srv) Serve() {}\ntype Srv struct{}\n"),
        ]);
        let (ix, st) = build(d.path());
        assert_eq!(st.files, 3);
        assert_eq!(st.lines, 10);
        assert_eq!(ix.search(d.path(), "where is the http header parsed", 5)[0].file, "src/http.rs");
        assert_eq!(ix.symbol("loginform", 5)[0].1, "web/App.tsx");
        assert_eq!(ix.symbol("Serve", 5)[0].0.line, 3);
        // A partial word must be found too.
        assert_eq!(ix.find(d.path(), "ttp_head", false, 9).unwrap().len(), 1);
        assert_eq!(ix.find(d.path(), "{}", false, 9).unwrap().len(), 2);
        assert_eq!(ix.find(d.path(), r"func.*Serve", true, 9).unwrap()[0].line, 3);
        assert_eq!(ix.enclosing("src/http.rs", 2).unwrap().name, "parse_http_header");
    }
    #[test] fn updates_only_what_changed() {
        let d = project(&[("a.py", "def alpha(): pass\n"), ("b.py", "def beta(): pass\n")]);
        build(d.path());
        assert_eq!(build(d.path()).1.updated, 0);
        std::fs::write(d.path().join("a.py"), "def gamma_ray(): pass\n").unwrap();
        std::fs::remove_file(d.path().join("b.py")).unwrap();
        let (ix, st) = build(d.path());
        assert_eq!((st.updated, st.removed, st.files), (1, 1, 1));
        assert!(ix.symbol("alpha", 1).is_empty() && ix.symbol("beta", 1).is_empty());
        assert_eq!(ix.symbol("gamma_ray", 1).len(), 1);
        assert_eq!(ix.search(d.path(), "gamma", 3).len(), 1);
    }
    #[test] fn very_long_words_are_still_found() {
        let w = "a".repeat(300);
        let d = project(&[("a.js", &format!("x = '{w}'"))]);
        assert_eq!(build(d.path()).0.find(d.path(), "aaaa", false, 5).unwrap().len(), 1);
    }
    #[test] fn a_damaged_index_is_rebuilt() {
        let d = project(&[("a.py", "def alpha(): pass\n")]);
        build(d.path());
        std::fs::write(index_path(d.path()), b"garbage").unwrap();
        assert_eq!(build(d.path()).0.symbol("alpha", 1).len(), 1);
    }
    #[test] fn symbols_in_many_languages() {
        let has = |s: &str, l, n: &str| assert!(symbols_of(s.as_bytes(), l).iter().any(|x| x.0 == n), "{n} in {s}");
        has("static int add(int a, int b) {\n return a+b; }", Lang::C, "add");
        has("void Foo::bar(int x) const {\n}", Lang::Cpp, "bar");
        has("#define MAX 3", Lang::C, "MAX");
        has("export const useThing = (a: string): number => 1", Lang::Tsx, "useThing");
        has("public class A {\n  public static void main(String[] a) {\n }}", Lang::Java, "main");
        has("async def go(): pass", Lang::Python, "go");
        has("def grüß(n): pass", Lang::Python, "grüß");
        has("\u{feff}def first(): pass", Lang::Python, "first");
        has("# ä\nfunction naïve() {}", Lang::JavaScript, "naïve");
        assert!(symbols_of(b"// fn nope() {}", Lang::Rust).is_empty());
    }
}
