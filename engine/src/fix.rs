//! Fixing errors with a chain of methods. When one fails, the next one runs:
//!
//!   0. compiler  apply the fix the compiler itself marked as safe (no model)
//!   1. patch     show the model only the lines around the error
//!   2. context   add the whole function, related definitions and offline docs
//!   3. loop      let the model try again, reading why each attempt failed
//!
//! Nothing counts as fixed because a model says so. Every change is written,
//! checked with the same tool that found the error, and taken back if the error
//! is still there, a new one appears, or the change only hides the problem.

use crate::diag::{check, trace, Diagnostic, Edit, Report};
use crate::docs;
use crate::index::{read_text, state_dir, words, Index};
use crate::lang::{lex, Kind, Lang};
use crate::model::{code_block, Model};
use crate::proc::{run_with_secrets, which};
use anyhow::{bail, Context, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::LazyLock;
use std::time::{Duration, Instant};

#[derive(Serialize, Clone, Debug)]
pub struct Attempt { pub method: String, pub ok: bool, pub reason: String, pub seconds: f64 }

#[derive(Serialize, Debug)]
pub struct Outcome {
    pub fixed: bool,
    pub target: Diagnostic,
    pub attempts: Vec<Attempt>,
    pub diff: String,
    /// What proved the fix. Compiling is not the same as being correct.
    pub verified_by: String,
    pub note: String,
}

/// What has to become true for a change to be kept.
pub enum Goal {
    Check(Report),
    /// A command that must pass. `before` identifies the failure being worked
    /// on: when a project has several bugs, fixing one makes the next appear.
    Command { argv: Vec<String>, before: Failure },
}

#[derive(Clone, PartialEq, Debug)]
pub struct Failure { error: String, places: Vec<String> }

const MOVED_ON: &str = "the failure moved on to the next problem";

pub struct Fixer<'a> {
    pub root: &'a Path,
    pub ix: &'a Index,
    pub model: Option<&'a Model>,
    pub trusted: bool,
    pub cancel: &'a AtomicBool,
    pub progress: &'a dyn Fn(&str),
    pub methods: Vec<String>,
}

pub const METHODS: &[&str] = &["compiler", "patch", "context", "loop"];

struct Window { start: usize, end: usize }

impl Fixer<'_> {
    pub fn fix(&self, target: &Diagnostic, goal: &Goal) -> Result<Outcome> {
        let path = self.root.join(&target.file);
        let original = std::fs::read(&path).with_context(|| format!("cannot read {}", target.file))?;
        let mut out = Outcome { fixed: false, target: target.clone(), attempts: vec![], diff: String::new(), verified_by: String::new(), note: String::new() };
        let text = match String::from_utf8(original.clone()) { Ok(t) => t, Err(_) => bail!("{} is not UTF-8 text, so it was left alone", target.file) };
        let lang = Lang::from_path(&target.file).unwrap_or(Lang::Text);

        for method in METHODS.iter().filter(|m| self.methods.is_empty() || self.methods.iter().any(|x| x == *m)) {
            if self.cancel.load(Ordering::Relaxed) { bail!("stopped"); }
            let start = Instant::now();
            (self.progress)(match *method {
                "compiler" => "trying the compiler's own fix",
                "patch" => "trying a small patch",
                "context" => "reading related code, then trying again",
                _ => "working out the cause",
            });
            let res = match *method {
                "compiler" if target.edits.is_empty() => continue,
                "compiler" => self.compiler(target, goal),
                _ if self.model.is_none() => { out.note = "No model is installed, so only compiler fixes were tried.".into(); continue }
                "patch" => self.ask(target, goal, &text, lang, Window::small(&text, lang, self.ix, target), false, 1),
                "context" => self.ask(target, goal, &text, lang, Window::function(&text, lang, self.ix, target, 80), true, 1),
                _ => {
                    // Some mistakes need a change in two places, such as a
                    // function and its caller. A short file is shown whole.
                    let n = text.trim_end().split('\n').count();
                    let w = if n <= 90 { Window { start: 0, end: n } } else { Window::function(&text, lang, self.ix, target, 120) };
                    self.ask(target, goal, &text, lang, w, true, 3)
                }
            };
            let seconds = start.elapsed().as_secs_f64();
            match res {
                Ok((diff, by, note)) => {
                    out.attempts.push(Attempt { method: method.to_string(), ok: true, reason: String::new(), seconds });
                    return Ok(Outcome { fixed: true, diff, verified_by: by, note, ..out });
                }
                Err(e) => out.attempts.push(Attempt { method: method.to_string(), ok: false, reason: format!("{e:#}"), seconds }),
            }
            if self.cancel.load(Ordering::Relaxed) { bail!("stopped"); }
        }
        Ok(out)
    }

    fn compiler(&self, t: &Diagnostic, goal: &Goal) -> Result<(String, String, String)> {
        let mut files: HashMap<&str, Vec<&Edit>> = HashMap::new();
        for e in &t.edits { files.entry(&e.file).or_default().push(e); }
        let mut changes = vec![];
        for (f, mut edits) in files {
            let old = std::fs::read(self.root.join(f))?;
            let mut new = old.clone();
            edits.sort_by_key(|e| std::cmp::Reverse(e.start));
            for e in edits {
                if e.start > e.end || e.end > new.len() { bail!("the compiler's fix does not match the file any more"); }
                new.splice(e.start..e.end, e.text.bytes());
            }
            changes.push((f.to_string(), old, new));
        }
        self.try_change(t, goal, changes, None)
    }

    #[allow(clippy::too_many_arguments)]
    fn ask(&self, t: &Diagnostic, goal: &Goal, text: &str, lang: Lang, w: Window, context: bool, turns: usize) -> Result<(String, String, String)> {
        let model = self.model.context("no model")?;
        let lines: Vec<&str> = text.split('\n').collect();
        let crlf = lines.first().is_some_and(|l| l.ends_with('\r'));
        let old: Vec<&str> = lines[w.start..w.end].iter().map(|l| l.trim_end_matches('\r')).collect();
        let mut prompt = format!("File: {}\nProblem on line {}: {}\n", t.file, t.line, t.message);
        if !t.text.is_empty() { prompt += &format!("That line is: {}\n", t.text.trim()); }
        if !t.help.is_empty() { prompt += &format!("Hint: {}\n", t.help.chars().take(500).collect::<String>()); }
        if context {
            for d in docs::guide(&format!("{} {}", t.code, t.message), Some(lang.name())).iter().take(1) { prompt += &format!("How to fix this kind of problem: {}\n", d.body); }
            let defs = self.definitions(t, &old.join("\n"));
            if !defs.is_empty() { prompt += &format!("\nRelated definitions from this project, for reference only:\n```{}\n{defs}```\n", lang.name()); }
        }
        prompt += &format!("\nLines {} to {} of the file:\n```{}\n{}\n```\n\n{}", w.start + 1, w.end, lang.name(), old.join("\n"),
            if turns > 1 { "First explain in one or two sentences what these lines do wrong, using the actual values from the problem. Then give the corrected version of exactly these lines in one code block. The code must change." }
            else { "Reply with the corrected version of exactly these lines in one code block. Change only what the problem needs." });
        let mut chat = vec![
            ("system", format!("You repair {} code. {} You never delete working code, never add placeholder comments, and never silence an error instead of fixing it.", lang.name(), if turns > 1 { "You reason briefly, then give exactly one code block." } else { "You reply with one code block and nothing else." })),
            ("user", prompt),
        ];
        let max = (old.join("\n").len() * 2 / 3 + if turns > 1 { 600 } else { 300 }).min(3000);
        let mut last = anyhow::anyhow!("the model gave no answer");
        for turn in 0..turns {
            let heat = [0.0, 0.3, 0.6][turn.min(2)];
            if turn > 0 { (self.progress)(&format!("trying again, {} of 3", turn + 1)); }
            // The first try of the loop starts warmer than the methods before it,
            // which already gave the same model's single best guess.
            let (reply, _) = model.chat(&chat, if turns > 1 { heat + 0.2 } else { heat }, max, self.cancel, &mut |_| {})?;
            if std::env::var_os("FENVYR_DEBUG").is_some() { eprintln!("--- prompt\n{}\n--- reply\n{reply}", chat.last().map_or("", |c| &c.1)); }
            let res = (|| {
                let code = code_block(&reply).context("the model's answer was cut off")?;
                let new = reindent(&old, &code);
                guard(&old, &new)?;
                let eol = if crlf { "\r\n" } else { "\n" };
                let mut all: Vec<String> = lines[..w.start].iter().map(|l| l.trim_end_matches('\r').to_string()).collect();
                all.extend(new);
                all.extend(lines[w.end..].iter().map(|l| l.trim_end_matches('\r').to_string()));
                let mut whole = all.join(eol);
                if lang == Lang::Go { whole = go_imports(&whole, eol); }
                self.try_change(t, goal, vec![(t.file.clone(), text.as_bytes().to_vec(), whole.into_bytes())], Some(&w))
            })();
            match res {
                Ok(r) => return Ok(r),
                Err(e) => {
                    chat.push(("assistant", reply));
                    chat.push(("user", if format!("{e:#}").contains("changed nothing") { format!("You gave back the same code, and that code is wrong: {}\nName the exact expression that gives the wrong result, work out by hand what it should be, then give the lines with that expression changed, in one code block.", t.message.lines().next().unwrap_or("")) }
                        else { format!("That did not work: {e:#}\nSay what is still wrong, then give a different corrected version of the same lines, in one code block.") }));
                    if chat.iter().map(|c| c.1.len()).sum::<usize>() > 16000 { chat.drain(2..chat.len() - 2); }
                    last = e;
                }
            }
        }
        Err(last)
    }

    /// Definitions of the names used near the error, found through the index.
    fn definitions(&self, t: &Diagnostic, code: &str) -> String {
        let mut names: Vec<String> = vec![];
        for s in [t.message.as_str(), t.text.as_str(), code] { words(s.as_bytes(), false, |w| if w.len() > 2 && !names.iter().any(|n| n == w) { names.push(w.into()) }); }
        let mut out = String::new();
        for n in names.iter().take(60) {
            for (s, file) in self.ix.symbol(n, 2) {
                if file == t.file && s.line.abs_diff(t.line) < 3 { continue; }
                let Ok(src) = read_text(&self.root.join(file)) else { continue };
                let body: Vec<&str> = src.lines().skip(s.line as usize - 1).take(8).collect();
                out += &format!("// {file}:{}\n{}\n", s.line, body.join("\n"));
                if out.len() > 2500 { return out.chars().take(2500).collect::<String>() + "\n"; }
            }
        }
        out
    }

    /// Writes the change, checks it, and puts the old files back unless it helped.
    fn try_change(&self, t: &Diagnostic, goal: &Goal, changes: Vec<(String, Vec<u8>, Vec<u8>)>, w: Option<&Window>) -> Result<(String, String, String)> {
        if changes.iter().all(|(_, a, b)| a == b) { bail!("the answer changed nothing"); }
        let backup = Backup::save(self.root, &changes)?;
        for (f, _, new) in &changes {
            if let Err(e) = std::fs::write(self.root.join(f), new) { backup.restore(self.root)?; return Err(e).with_context(|| format!("cannot write {f}")); }
        }
        match self.verify(t, goal, &changes, w) {
            Ok((by, note)) => Ok((changes.iter().map(|(f, a, b)| diff(f, &String::from_utf8_lossy(a), &String::from_utf8_lossy(b))).collect(), by, note)),
            Err(e) => { backup.restore(self.root)?; Err(e) }
        }
    }

    fn verify(&self, t: &Diagnostic, goal: &Goal, changes: &[(String, Vec<u8>, Vec<u8>)], w: Option<&Window>) -> Result<(String, String)> {
        let before = match goal {
            Goal::Command { argv, before } => {
                let o = run_command(self.root, argv)?;
                if o.ok { return Ok((format!("`{}` passes", argv.join(" ")), String::new())); }
                let text = format!("{}\n{}", o.stdout, o.stderr);
                let now = self.failure(&text);
                // A file that no longer parses also fails differently, so rule that out.
                let broken = check(self.root, self.ix, Some(&t.file), false, &|_| {}).diagnostics.iter().any(|d| d.file == t.file && d.is_error());
                if now != *before && !broken && !now.error.is_empty() { return Ok((MOVED_ON.into(), String::new())); }
                bail!("{}{}", if broken { "the file no longer parses: " } else { "still failing: " }, summary(&text));
            }
            Goal::Check(r) => r,
        };
        let after = check(self.root, self.ix, Some(&t.file), self.trusted, &|_| {});
        if after.ran.len() < before.ran.len() { bail!("the checker could not run after the change: {}", after.skipped.join("; ")); }
        let same = |r: &Report| r.diagnostics.iter().filter(|d| d.key() == t.key()).count();
        if same(&after) >= same(before) { bail!("the same problem is still there: {}", t.message); }
        let known: Vec<_> = before.diagnostics.iter().map(|d| d.key()).collect();
        let fresh: Vec<&Diagnostic> = after.diagnostics.iter().filter(|d| d.is_error() && !known.contains(&d.key())).collect();
        // Fixing one error often lets the compiler reach errors it had not got
        // to yet. Those are fine, unless they are in the lines just changed.
        let grown = changes.first().map_or(0, |(_, a, b)| b.iter().filter(|&&c| c == b'\n').count() as i64 - a.iter().filter(|&&c| c == b'\n').count() as i64);
        let ours = fresh.iter().find(|d| d.file == t.file && w.is_none_or(|w| (d.line as i64) > w.start as i64 && (d.line as i64) <= w.end as i64 + grown));
        if let Some(d) = ours { bail!("the change causes a new error on line {}: {}", d.line, d.message); }
        let note = if fresh.is_empty() { String::new() } else { format!("{} more error(s) can be seen now that this one is gone.", fresh.len()) };
        Ok((after.ran.last().cloned().unwrap_or_default(), note))
    }

    pub fn failure(&self, output: &str) -> Failure {
        Failure { error: error_line(output), places: trace(self.root, self.ix, output).into_iter().filter(|f| f.in_project).map(|f| f.text).collect() }
    }

    /// Turns the output of a failing command into a place to start fixing.
    pub fn locate(&self, output: &str) -> Result<Diagnostic> {
        let message = summary(output);
        // What the test expected is often the only clue to a logic mistake.
        let tests: Vec<String> = trace(self.root, self.ix, output).into_iter().filter(|f| f.in_project && !f.text.is_empty() && is_test(&f.file, &f.text)).map(|f| format!("this must hold: {}", f.text)).take(3).collect();
        let help = tests.join("\n");
        let mk = |file: &str, line: u32| Diagnostic { file: file.into(), line, col: 1, severity: "error".into(), code: String::new(), message: message.clone(), source: "command".into(), help: help.clone(), edits: vec![],
            text: read_text(&self.root.join(file)).ok().and_then(|t| t.lines().nth(line as usize - 1).map(|l| l.trim().to_string())).unwrap_or_default() };
        let mut frames: Vec<_> = trace(self.root, self.ix, output).into_iter().filter(|f| f.in_project && f.line > 0).collect();
        // Python prints the innermost call last, the others print it first.
        if output.contains("Traceback (most recent call last)") { frames.reverse(); }
        if let Some(f) = frames.iter().find(|f| !is_test(&f.file, &f.text)) { return Ok(mk(&f.file, f.line)); }
        // A failed test names the test, not the bug: follow it to the code it calls.
        for f in &frames {
            let src = read_text(&self.root.join(&f.file)).unwrap_or_default();
            let near: Vec<&str> = src.lines().skip((f.line as usize).saturating_sub(12)).take(14).collect();
            let mut names = vec![];
            for l in near.iter().rev() { words(l.as_bytes(), false, |w| if !names.contains(&w.to_string()) { names.push(w.to_string()) }); }
            for n in names { if let Some((s, file)) = self.ix.symbol(&n, 5).into_iter().find(|(s, file)| s.kind == "function" && !is_test(file, "")) { return Ok(mk(file, s.line)); } }
        }
        bail!("the output does not name a file in this project. Say where to look with --at file:line")
    }
}

fn is_test(file: &str, line: &str) -> bool {
    let f = file.to_lowercase();
    f.split('/').any(|p| p == "tests" || p == "test" || p == "__tests__") || f.contains("_test.") || f.contains(".test.") || f.contains(".spec.") || f.rsplit('/').next().is_some_and(|n| n.starts_with("test")) || line.contains("assert")
}

pub fn run_command(root: &Path, argv: &[String]) -> Result<crate::proc::Output> {
    let exe = which(&argv[0]).with_context(|| format!("{} was not found", argv[0]))?;
    let o = run_with_secrets(Command::new(exe).args(&argv[1..]).env("GOTOOLCHAIN", "local"), root, None, Duration::from_secs(120))?;
    if o.timed_out { bail!("`{}` ran for more than 2 minutes", argv.join(" ")); }
    Ok(o)
}

/// The line that names the error. Python puts it last, the others first.
pub fn error_line(out: &str) -> String {
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^\s*(?:\w*\.)*\w*(?:error|exception)\b(?:\s*\[[^\]]*\])?\s*:?|panicked at|^panic:|^\s*\S+_test\.go:\d+:|assertion|^fatal").unwrap());
    let mut hits = out.lines().filter(|l| RE.is_match(l) && !l.contains("node:internal") && !l.trim_start().starts_with("throw "));
    let hit = if out.contains("Traceback (most recent call last)") { hits.next_back() } else { hits.next() };
    hit.unwrap_or("").trim().to_string()
}

/// Command output without the runtime's own stack frames.
fn summary(out: &str) -> String {
    let keep: Vec<&str> = out.lines().map(|l| l.trim_end()).filter(|l| !l.trim().is_empty() && !["node:internal", "Node.js v", "at Module.", "at Object.<anonymous>", "at wrapModuleLoad", "RUST_BACKTRACE", "generatedMessage", "diff: 'simple'", "throw new AssertionError", "node:assert:", "code: 'ERR_"].iter().any(|x| l.contains(x))).collect();
    let part = if out.contains("Traceback (most recent call last)") { &keep[keep.len().saturating_sub(12)..] } else { &keep[..keep.len().min(16)] };
    let first = error_line(out);
    let body: String = part.join("\n").chars().take(1000).collect();
    if first.is_empty() || body.starts_with(&first) { body } else { format!("{first}\n{body}") }
}

/// Makes several steps one undoable change.
pub fn merge_backups(root: &Path, originals: &[(String, Vec<u8>)], since: &[std::path::PathBuf]) -> Result<()> {
    let changes = originals.iter().map(|(f, old)| Ok((f.clone(), old.clone(), std::fs::read(root.join(f))?))).collect::<Result<Vec<_>>>()?;
    Backup::save(root, &changes)?;
    for d in since { let _ = std::fs::remove_dir_all(d); }
    Ok(())
}

pub fn backups(root: &Path) -> Vec<std::path::PathBuf> {
    let mut v: Vec<_> = std::fs::read_dir(root.join(".fenvyr/backups")).into_iter().flatten().flatten().map(|e| e.path()).collect();
    v.sort();
    v
}

impl Window {
    fn around(text: &str, line: u32, n: usize) -> Window {
        let total = text.split('\n').count();
        let l = (line as usize).clamp(1, total) - 1;
        Window { start: l.saturating_sub(n), end: (l + n + 1).min(total) }
    }
    /// A few lines, or the whole function when it is short: half a function
    /// invites a small model to make up the other half.
    fn small(text: &str, lang: Lang, ix: &Index, t: &Diagnostic) -> Window {
        let f = Window::function(text, lang, ix, t, 14);
        if f.end - f.start <= 14 { f } else { Window::around(text, t.line, 4) }
    }
    /// The function around the error, or a wide window if there is none.
    fn function(text: &str, lang: Lang, ix: &Index, t: &Diagnostic, max: usize) -> Window {
        let wide = Window::around(text, t.line, 15);
        let Some(s) = ix.enclosing(&t.file, t.line).filter(|s| s.kind == "function") else { return wide };
        let start = s.line as usize - 1;
        let lines: Vec<&str> = text.split('\n').collect();
        if start >= lines.len() { return wide; }
        let end = if lang == Lang::Python {
            let ind = |l: &str| l.len() - l.trim_start().len();
            let base = ind(lines[start]);
            (start + 1..lines.len()).find(|&i| !lines[i].trim().is_empty() && ind(lines[i]) <= base && !lines[i].trim_start().starts_with(')')).unwrap_or(lines.len())
        } else {
            let from: usize = lines[..start].iter().map(|l| l.len() + 1).sum();
            let x = lex(text.as_bytes(), lang);
            let (mut depth, mut end) = (0i32, None);
            for (i, b) in text.bytes().enumerate().skip(from) {
                if x.kinds[i] != Kind::Code { continue; }
                match b { b'{' => depth += 1, b'}' => { depth -= 1; if depth <= 0 { end = Some(i); break; } } _ => {} }
            }
            end.map_or(lines.len(), |e| text.as_bytes()[..e].iter().filter(|&&b| b == b'\n').count() + 1)
        };
        if (t.line as usize) > end || end - start > max { return wide; }
        Window { start, end }
    }
}

/// Small models often drop the indentation the whole block shares.
fn reindent(old: &[&str], new: &str) -> Vec<String> {
    let ind = |l: &str| l.len() - l.trim_start().len();
    let first = |ls: &[&str]| ls.iter().find(|l| !l.trim().is_empty()).map(|l| l.to_string()).unwrap_or_default();
    let mut ls: Vec<&str> = new.split('\n').map(|l| l.trim_end_matches('\r')).collect();
    // Keep blank lines at the edges the same as in the original.
    while ls.first().is_some_and(|l| l.trim().is_empty()) { ls.remove(0); }
    while ls.last().is_some_and(|l| l.trim().is_empty()) { ls.pop(); }
    let (a, b) = (first(old), first(&ls));
    let pad = if ind(&a) > ind(&b) { a[..ind(&a) - ind(&b)].to_string() } else { String::new() };
    let mut out: Vec<String> = old.iter().take_while(|l| l.trim().is_empty()).map(|l| l.to_string()).collect();
    if out.len() < old.len() {
        out.extend(ls.iter().map(|l| if l.is_empty() { String::new() } else { format!("{pad}{l}") }));
        let blanks: Vec<String> = old.iter().rev().take_while(|l| l.trim().is_empty()).map(|l| l.to_string()).collect();
        out.extend(blanks);
    }
    out
}

/// Adds missing standard library imports. The model only sees part of the file,
/// so it cannot do this itself, and Go refuses to build without them.
fn go_imports(src: &str, eol: &str) -> String {
    const STD: &[&str] = &["bufio", "bytes", "context", "encoding/json", "errors", "fmt", "io", "log", "maps", "math", "net/http", "os", "path/filepath", "slices", "sort", "strconv", "strings", "sync", "time", "unicode", "unicode/utf8"];
    let code = lex(src.as_bytes(), Lang::Go).mask(src.as_bytes(), &[Kind::Code]);
    let missing: Vec<String> = STD.iter().filter(|p| {
        let name = p.rsplit('/').next().unwrap_or(p);
        let used = Regex::new(&format!(r"(?:^|[^\w.]){name}\.[A-Z]")).unwrap().is_match(&code);
        let local = Regex::new(&format!(r"\b{name}\b\s*(?::=|,|=[^=]|\s[\w*\[])")).unwrap().is_match(&code);
        used && !local && !src.contains(&format!("\"{p}\""))
    }).map(|p| format!("\"{p}\"")).collect();
    if missing.is_empty() { return src.to_string(); }
    if let Some(i) = src.find("import (") {
        let at = i + "import (".len();
        return format!("{}{}{}", &src[..at], missing.iter().map(|m| format!("{eol}\t{m}")).collect::<String>(), &src[at..]);
    }
    let Some(m) = Regex::new(r"(?m)^package \w+[^\r\n]*").unwrap().find(src) else { return src.to_string() };
    let add = if missing.len() == 1 { format!("{eol}{eol}import {}", missing[0]) } else { format!("{eol}{eol}import ({}{eol})", missing.iter().map(|m| format!("{eol}\t{m}")).collect::<String>()) };
    format!("{}{add}{}", &src[..m.end()], &src[m.end()..])
}

/// Turns down answers that make an error disappear without fixing it.
fn guard(old: &[&str], new: &[String]) -> Result<()> {
    let count = |it: &mut dyn Iterator<Item = &str>| it.filter(|l| !l.trim().is_empty()).count();
    let (a, b) = (count(&mut old.iter().copied()), count(&mut new.iter().map(|s| s.as_str())));
    if b == 0 || (a > 3 && b * 10 < a * 6) { bail!("the answer deleted working code"); }
    if b > a * 3 + 12 { bail!("the answer rewrote far more than the problem needs"); }
    let (o, n) = (old.join("\n"), new.join("\n"));
    for s in ["todo!(", "unimplemented!(", "@ts-ignore", "@ts-expect-error", "@ts-nocheck", "as any", "#[allow(", "# type: ignore", "# noqa", "//nolint", "eslint-disable", "#pragma GCC diagnostic", "// ...", "# ...", "rest of the code", "existing code"] {
        if n.matches(s).count() > o.matches(s).count() { bail!("the answer hides the problem with `{s}`"); }
    }
    Ok(())
}

// --------------------------------------------------------------------- undo

#[derive(Serialize, Deserialize)]
struct Saved { file: String, after: u64 }
struct Backup { dir: std::path::PathBuf }

fn hash(b: &[u8]) -> u64 { b.iter().fold(0xcbf29ce484222325, |h, &x| (h ^ x as u64).wrapping_mul(0x100000001b3)) }

impl Backup {
    fn save(root: &Path, changes: &[(String, Vec<u8>, Vec<u8>)]) -> Result<Backup> {
        let base = state_dir(root)?.join("backups");
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos();
        let dir = base.join(format!("{now:030}"));
        std::fs::create_dir_all(&dir)?;
        for (i, (_, old, _)) in changes.iter().enumerate() { std::fs::write(dir.join(i.to_string()), old)?; }
        let list: Vec<Saved> = changes.iter().map(|(f, _, new)| Saved { file: f.clone(), after: hash(new) }).collect();
        std::fs::write(dir.join("files.json"), serde_json::to_vec(&list)?)?;
        Ok(Backup { dir })
    }
    fn restore(self, root: &Path) -> Result<Vec<String>> {
        let list: Vec<Saved> = serde_json::from_slice(&std::fs::read(self.dir.join("files.json"))?)?;
        for (i, s) in list.iter().enumerate() {
            std::fs::write(root.join(&s.file), std::fs::read(self.dir.join(i.to_string()))?).with_context(|| format!("could not restore {}. The original is in {}", s.file, self.dir.display()))?;
        }
        std::fs::remove_dir_all(&self.dir)?;
        Ok(list.into_iter().map(|s| s.file).collect())
    }
}

/// Takes back the newest fix, unless the file was edited since.
pub fn undo(root: &Path) -> Result<Vec<String>> {
    let dir = backups(root).pop().context("there is no fix to undo")?;
    let list: Vec<Saved> = serde_json::from_slice(&std::fs::read(dir.join("files.json"))?)?;
    for s in &list {
        if std::fs::read(root.join(&s.file)).map(|b| hash(&b)).ok() != Some(s.after) { bail!("{} was edited after the fix, so it was left alone. The old version is in {}", s.file, dir.display()); }
    }
    Backup { dir }.restore(root)
}

/// Unified diff of one changed region, which is all a fix ever makes.
pub fn diff(file: &str, a: &str, b: &str) -> String {
    let (x, y): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
    let pre = x.iter().zip(&y).take_while(|(p, q)| p == q).count();
    let post = x[pre..].iter().rev().zip(y[pre..].iter().rev()).take_while(|(p, q)| p == q).count();
    let (from, xe, ye) = (pre.saturating_sub(2), x.len() - post, y.len() - post);
    let after = post.min(2);
    let mut s = format!("--- a/{file}\n+++ b/{file}\n@@ -{},{} +{},{} @@\n", from + 1, xe + after - from, from + 1, ye + after - from);
    for l in &x[from..pre] { s += &format!(" {l}\n"); }
    for l in &x[pre..xe] { s += &format!("-{l}\n"); }
    for l in &y[pre..ye] { s += &format!("+{l}\n"); }
    for l in &x[xe..xe + after] { s += &format!(" {l}\n"); }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup(files: &[(&str, &str)]) -> (tempfile::TempDir, Index) {
        let d = tempfile::tempdir().unwrap();
        for (p, s) in files { std::fs::write(d.path().join(p), s).unwrap(); }
        let ix = Index::refresh(d.path(), None, &|_, _| {}).unwrap().0;
        (d, ix)
    }
    const STOP: AtomicBool = AtomicBool::new(false);
    fn fixer<'a>(root: &'a Path, ix: &'a Index, stop: &'a AtomicBool) -> Fixer<'a> { Fixer { root, ix, model: None, trusted: false, cancel: stop, progress: &|_| {}, methods: vec![] } }

    #[test] fn a_good_change_is_kept_and_can_be_undone() {
        let bad = "void f(int x) {}\r\nint main() {\r\n  f(1;\r\n}\r\n";
        let (d, ix) = setup(&[("a.c", bad)]);
        let before = check(d.path(), &ix, Some("a.c"), false, &|_| {});
        let mut t = before.diagnostics[0].clone();
        let at = bad.find(";\r").unwrap();
        t.edits = vec![Edit { file: "a.c".into(), start: at, end: at, text: ")".into() }];
        let stop = STOP;
        let o = fixer(d.path(), &ix, &stop).fix(&t, &Goal::Check(before)).unwrap();
        assert!(o.fixed, "{:?}", o.attempts);
        assert!(o.diff.contains("+  f(1);"));
        assert_eq!(std::fs::read_to_string(d.path().join("a.c")).unwrap(), bad.replace("1;", "1);"));
        undo(d.path()).unwrap();
        assert_eq!(std::fs::read_to_string(d.path().join("a.c")).unwrap(), bad);
        assert!(undo(d.path()).is_err());
    }
    #[test] fn a_bad_change_is_taken_back() {
        let bad = "void f(int x) {}\nint main() {\n  f(1;\n}\n";
        let (d, ix) = setup(&[("a.c", bad)]);
        let before = check(d.path(), &ix, Some("a.c"), false, &|_| {});
        let mut t = before.diagnostics[0].clone();
        t.edits = vec![Edit { file: "a.c".into(), start: 0, end: 0, text: "/* no help */ ".into() }];
        let stop = STOP;
        let o = fixer(d.path(), &ix, &stop).fix(&t, &Goal::Check(before)).unwrap();
        assert!(!o.fixed && o.attempts[0].reason.contains("still there"));
        assert_eq!(std::fs::read_to_string(d.path().join("a.c")).unwrap(), bad);
    }
    #[test] fn undo_never_overwrites_newer_work() {
        let (d, _) = setup(&[("a.c", "old")]);
        Backup::save(d.path(), &[("a.c".into(), b"old".to_vec(), b"new".to_vec())]).unwrap();
        std::fs::write(d.path().join("a.c"), "my own edit").unwrap();
        assert!(undo(d.path()).is_err());
        assert_eq!(std::fs::read_to_string(d.path().join("a.c")).unwrap(), "my own edit");
    }
    #[test] fn cheating_answers_are_refused() {
        let old = ["a();", "b();", "c();", "d();", "e();"];
        let v = |s: &str| s.split('\n').map(String::from).collect::<Vec<_>>();
        assert!(guard(&old, &v("a();")).is_err());
        assert!(guard(&old, &v("a();\nb();\n// ... \nd();\ne();")).is_err());
        assert!(guard(&old, &v("a();\nb();\nc() as any;\nd();\ne();")).is_err());
        assert!(guard(&old, &v("a();\nb(1);\nc();\nd();\ne();")).is_ok());
    }
    #[test] fn lost_indentation_is_restored() {
        assert_eq!(reindent(&["", "    a", "      b"], "a2\n  b"), ["", "    a2", "      b"]);
        assert_eq!(reindent(&["  a", ""], "  a2"), ["  a2", ""]);
    }
    #[test] fn go_imports_are_added_once() {
        assert_eq!(go_imports("package a\n\nfunc f() { fmt.Println(1) }\n", "\n"), "package a\n\nimport \"fmt\"\n\nfunc f() { fmt.Println(1) }\n");
        assert_eq!(go_imports("package a\nimport (\n\t\"os\"\n)\nvar x = strconv.Itoa(1)\n", "\n"), "package a\nimport (\n\t\"strconv\"\n\t\"os\"\n)\nvar x = strconv.Itoa(1)\n");
        for same in ["package a\nimport \"fmt\"\nvar x = fmt.Sprint(1)", "package a\n// fmt.Println\n", "package a\nfunc f(log Logger) { log.Info(1) }"] { assert_eq!(go_imports(same, "\n"), same); }
    }
    #[test] fn windows_cover_the_function() {
        let src = "fn a() {}\nfn b() {\n  if x {\n    1\n  }\n  2\n}\nfn c() {}\n";
        let (_d, ix) = setup(&[("a.rs", src), ("a.py", "def f():\n  x\n\n  y\nz\n")]);
        let at = |f: &str, l| Diagnostic { file: f.into(), line: l, col: 1, severity: "error".into(), code: "".into(), message: "".into(), source: "".into(), help: "".into(), edits: vec![], text: "".into() };
        let w = Window::function(src, Lang::Rust, &ix, &at("a.rs", 4), 80);
        assert_eq!((w.start, w.end), (1, 7));
        let w = Window::function("def f():\n  x\n\n  y\nz\n", Lang::Python, &ix, &at("a.py", 2), 80);
        assert_eq!((w.start, w.end), (0, 4));
    }
    #[test] fn failing_tests_lead_to_the_code_they_call() {
        let (d, ix) = setup(&[("calc.py", "def add(a, b):\n    return a - b\n"), ("test_calc.py", "from calc import add\n\ndef test_add():\n    assert add(1, 2) == 3\n")]);
        let stop = STOP;
        let t = fixer(d.path(), &ix, &stop).locate("Traceback (most recent call last):\n  File \"test_calc.py\", line 4, in test_add\nAssertionError").unwrap();
        assert_eq!((t.file.as_str(), t.line), ("calc.py", 1));
        assert!(t.help.contains("add(1, 2) == 3"));
    }
    #[test] fn the_error_line_is_found() {
        assert_eq!(error_line("node:internal/x:1\nC:\\a.js:3\n  x\nTypeError: x is undefined\n    at f (a.js:3:1)\n"), "TypeError: x is undefined");
        assert_eq!(error_line("Traceback (most recent call last)\n  ValueError: a\nKeyError: 'b'\n"), "KeyError: 'b'");
        assert!(error_line("thread 'main' panicked at src/a.rs:1:1:\nboom").starts_with("thread"));
        assert_eq!(error_line("--- FAIL: TestA\n    a_test.go:5: got 1, want 2\n"), "a_test.go:5: got 1, want 2");
        assert_eq!(error_line("all good"), "");
    }
}
