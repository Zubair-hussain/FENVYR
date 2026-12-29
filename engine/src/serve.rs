//! One engine, two front doors: the command line calls `Engine::call` directly,
//! and `serve` offers the same calls as JSON lines for the Go interface.
//!
//!   in:  {"id":1,"method":"search","params":{"text":"login"}}
//!   out: {"id":1,"event":"progress","data":"..."}   zero or more
//!        {"id":1,"result":{...}}  or  {"id":1,"error":"..."}

use crate::diag::{self, Diagnostic};
use crate::fix::{self, Fixer, Goal, Outcome};
use crate::index::{read_text, Index, Stats};
use crate::lang::Lang;
use crate::model::{best, installed, Model};
use crate::{audit, create, docs, plugin};
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub struct Engine { root: PathBuf, ix: Option<Index>, stats: Option<Stats>, model: Option<Model>, cancel: Arc<AtomicBool>, talk: Vec<(bool, String)> }

type Emit<'a> = &'a (dyn Fn(&str, Value) + Sync);

impl Engine {
    pub fn new(root: &str, cancel: Arc<AtomicBool>) -> Result<Engine> {
        let p = std::fs::canonicalize(root).with_context(|| format!("the folder {root} does not exist"))?;
        // Compilers do not accept Windows' \\?\ paths.
        let s = p.to_string_lossy();
        let root = if let Some(r) = s.strip_prefix(r"\\?\").filter(|r| r.as_bytes().get(1) == Some(&b':')) { PathBuf::from(r) } else { p.clone() };
        if !root.is_dir() { bail!("{} is not a folder", root.display()); }
        Ok(Engine { root, ix: None, stats: None, model: None, cancel, talk: vec![] })
    }

    fn refresh(&mut self, emit: Emit) -> Result<()> {
        let (ix, st) = Index::refresh(&self.root, self.ix.take(), &|d, t| if d > 0 { emit("progress", json!(format!("reading {d} of {t} files"))) })?;
        self.ix = Some(ix);
        self.stats = Some(st);
        Ok(())
    }

    fn load_model(&mut self, p: &Value, emit: Emit) -> Result<()> { self.load_for(p, true, emit) }

    fn load_for(&mut self, p: &Value, code: bool, emit: Emit) -> Result<()> {
        let all = installed();
        let want = p["model"].as_str().unwrap_or("");
        let usual = best(code);
        let file = if want.is_empty() { usual.as_ref() } else { all.iter().find(|m| m.name == want).or_else(|| all.iter().find(|m| m.name.contains(want))) };
        let file = file.with_context(|| if all.is_empty() { "no model is installed. Put a .gguf file in ~/.fenvyr/models".to_string() } else { format!("no installed model matches {want}") })?;
        if self.model.as_ref().is_some_and(|m| m.name == file.name) { return Ok(()); }
        self.model = None;
        self.model = Some(Model::start(file, &|s| emit("progress", json!(s)))?);
        Ok(())
    }

    /// `file.rs:12`, checked to be a real file inside the project.
    fn place(&self, s: &str) -> Option<(String, u32)> {
        let (f, l) = s.trim().rsplit_once(':')?;
        let f = f.replace('\\', "/");
        let f = f.trim_start_matches("./");
        let ix = self.ix.as_ref()?;
        ix.files.iter().find(|r| r.path == f).map(|r| r.path.clone()).zip(l.parse().ok())
    }

