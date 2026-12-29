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
use crate::proc::{run, which};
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

