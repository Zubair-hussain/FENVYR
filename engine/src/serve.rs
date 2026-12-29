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

    pub fn call(&mut self, method: &str, p: &Value, emit: Emit) -> Result<Value> {
        let text = p["text"].as_str().unwrap_or("").trim().to_string();
        let limit = p["limit"].as_u64().unwrap_or(30).clamp(1, 1000) as usize;
        let progress = |s: &str| emit("progress", json!(s));
        let need = |what: &str| if text.is_empty() { bail!("{what}") } else { Ok(()) };
        let start = Instant::now();
        // A plain sentence can be a question about the project, small talk, or a wish for a picture.
        let method = if method == "talk" { need("say something")?; self.refresh(emit)?; self.route(&text) } else { method };
        if matches!(method, "index" | "search" | "find" | "symbol" | "errors" | "fix" | "explain" | "ask") { self.refresh(emit)?; }
        let trusted = diag::is_trusted(&self.root);
        Ok::<Value, anyhow::Error>(match method {
            "status" => json!({ "root": self.root, "trusted": trusted, "models": installed(), "model": self.model.as_ref().map(|m| &m.name), "index": self.stats, "version": env!("CARGO_PKG_VERSION") }),
            "index" => { let mut v = json!(self.stats); v["seconds"] = json!(start.elapsed().as_secs_f64()); v }
            "search" => { need("say what to search for")?; json!({ "hits": self.ix.as_ref().unwrap().search(&self.root, &text, limit) }) }
            "find" => { need("say what text to find")?; json!({ "hits": self.ix.as_ref().unwrap().find(&self.root, &text, p["regex"] == true, limit)? }) }
            "symbol" => { need("say which name to look up")?; json!({ "symbols": self.ix.as_ref().unwrap().symbol(&text, limit).iter().map(|(s, f)| json!({ "name": s.name, "kind": s.kind, "file": f, "line": s.line })).collect::<Vec<_>>() }) }
            "errors" => {
                let ix = self.ix.as_ref().unwrap();
                let only = (!text.is_empty()).then(|| text.replace('\\', "/").trim_start_matches("./").to_string());
                if let Some(o) = &only { if !ix.files.iter().any(|f| f.path == *o) { bail!("{o} is not a source file in this project"); } }
                let mut r = diag::check(&self.root, ix, only.as_deref(), trusted, &progress);
                if let Some(o) = &only { r.diagnostics.retain(|d| d.file == *o); }
                let mut v = json!(r);
                v["trusted"] = json!(trusted);
                v["seconds"] = json!(start.elapsed().as_secs_f64());
                v
            }
            "fix" => self.fix(p, &text, trusted, emit)?,
            "undo" => json!({ "restored": fix::undo(&self.root)? }),
            "explain" => { need("give a file:line, or paste an error")?; self.explain(p, &text, emit)? }
            "ask" => { need("ask a question")?; self.ask(p, &text, emit)? }
            "chat" => { need("say something")?; self.chat(p, &text, emit)? }
            "new" => {
                // An older chat can be continued: the page sends back what was said in it.
                self.talk = p["history"].as_array().into_iter().flatten().filter_map(|t| Some((t[0].as_bool()?, t[1].as_str()?.to_string()))).collect();
                json!({ "new": true })
            }
            "image" => { need("describe the picture")?; self.image(p, &text, &[], emit)? }
            "edit" => { need("say what to change")?; let (from, wish) = self.picture_in(&text)?; self.image(p, &wish, &[from], emit)? }
            "video" => { need("say what the video is about")?; self.video(p, &text, emit)? }
            "plugins" => json!({ "plugins": plugin::all() }),
            "plugin" => {
                let (what, name) = text.split_once(' ').unwrap_or((&text, ""));
                let name = name.trim();
                match what {
                    "" | "list" => json!({ "plugins": plugin::all() }),
                    "add" => json!({ "added_plugin": plugin::add(Path::new(name))? }),
                    "remove" => { plugin::remove(name)?; json!({ "removed_plugin": name }) }
                    "on" | "off" => { plugin::switch(name, what == "on")?; json!({ "plugins": plugin::all() }) }
                    _ => bail!("use: plugin list, plugin add FOLDER, plugin remove NAME, plugin on NAME or plugin off NAME"),
                }
            }
            "docs" => match p["add"].as_str() {
                Some(d) => json!({ "added": docs::add(Path::new(d))? }),
                None => { need("say what to look up")?; json!({ "docs": docs::lookup(&text, None) }) }
            },
            "trust" | "untrust" => { diag::set_trusted(&self.root, method == "trust")?; json!({ "trusted": method == "trust", "root": self.root }) }
            "models" => json!({ "models": installed() }),
            // Everything else is a plugin's command. Web and terminal use "plugin_run".
            m => {
                let (name, text) = if m == "plugin_run" { (p["command"].as_str().unwrap_or(""), text) } else { (m, text) };
                self.plugin(&plugin::command(name)?, p, &text, start, emit)?
            }
        }).map(|mut v: Value| { if v.is_object() && v.get("as").is_none() { v["as"] = json!(method); } v })
    }

