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
use crate::watchdog::{self, Kind};
use crate::{audit, cloud, create, docs, plugin, skill};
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
        // Without a choice the cloud only answers when nothing is installed here.
        let far = if want.starts_with("cloud/") { Some(want) } else { (want.is_empty() && all.is_empty() && cloud::account().is_some()).then_some(cloud::USUAL) };
        if let Some(name) = far { self.model = None; self.model = Some(Model::cloud(name)?); return Ok(()); }
        let usual = best(code);
        let file = if want.is_empty() { usual.as_ref() } else { all.iter().find(|m| m.name == want).or_else(|| all.iter().find(|m| m.name.contains(want))) };
        let file = file.with_context(|| if all.is_empty() { "no model is installed. Put a .gguf file in ~/.fenvyr/models, or connect the cloud models".to_string() } else { format!("no installed model matches {want}") })?;
        if self.model.as_ref().is_some_and(|m| m.name == file.name && m.usable()) { return Ok(()); }
        self.model = None;
        watchdog::before(Kind::Model, &self.cancel, &|s| emit("progress", json!(s)))?;
        self.model = Some(Model::start(file, &|s| emit("progress", json!(s)))?);
        Ok(())
    }

    /// `file.rs:12`, checked to be a real file inside the project.
    fn place(&self, s: &str) -> Option<(String, u32)> {
        let (f, l) = split_place(s)?;
        let ix = self.ix.as_ref()?;
        ix.files.iter().find(|r| r.path == f).map(|r| (r.path.clone(), l))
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
            "status" => json!({ "root": self.root, "trusted": trusted, "models": installed(), "cloud": cloud::models(), "model": self.model.as_ref().map(|m| &m.name), "index": self.stats, "version": env!("CARGO_PKG_VERSION") }),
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
            "skills" => skill::list(&text, p["all"] == true),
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
            "models" => json!({ "models": installed(), "cloud": cloud::models() }),
            "cloud" => cloud::command(&text)?,
            "watchdog" => watchdog::command(&text)?,
            // Everything else is the command of a plugin or a skill. Web and terminal use "plugin_run".
            m => {
                let (name, text) = if m == "plugin_run" { (p["command"].as_str().unwrap_or(""), text) } else { (m, text) };
                match (plugin::command(name), skill::find(name)) {
                    (Ok(g), _) => self.plugin(&g, p, &text, start, emit)?,
                    (_, Some((r, s))) => self.skill(r, s, p, &text, emit)?,
                    // The name of a repository shows its skills.
                    _ if skill::is_repo(name) => { let mut v = skill::list(name, false); v["as"] = json!("skills"); v }
                    (Err(e), _) => return Err(e),
                }
            }
        }).map(|mut v: Value| { if v.is_object() && v.get("as").is_none() { v["as"] = json!(method); } v })
    }

    fn plugin(&mut self, g: &plugin::Plugin, p: &Value, text: &str, start: Instant, emit: Emit) -> Result<Value> {
        match g.about.kind.as_str() {
            "audit" => {
                self.refresh(emit)?;
                // /sightaud runs the rules of every audit plugin that is on. Another audit command runs its own.
                let mut rules = vec![];
                for q in plugin::all().iter().filter(|q| q.on && q.about.kind == "audit" && (q.about.name == g.about.name || (g.about.name == "sightaud" && !q.about.alone))) { rules.extend(audit::parse(&q.rules_json)?); }
                let a = audit::audit(&rules, &self.root, self.ix.as_ref().unwrap(), Some(text), p["tests"] == true)?;
                if a.files == 0 { bail!("there are no source files in {}", if text.is_empty() { "this folder" } else { text }); }
                let mut v = json!(a);
                match p["format"].as_str() { Some("md") => v["markdown"] = json!(audit::markdown(&a)), Some("sarif") => v["sarif"] = audit::sarif(&a, &rules), _ => {} }
                v["seconds"] = json!(start.elapsed().as_secs_f64());
                v["as"] = json!("sightaud");
                v["plugin"] = json!(g.about.name);
                Ok(v)
            }
            "prompt" => {
                self.refresh(emit)?;
                let mut prompt = g.about.prompt.replace("{text}", text);
                let mut sources = vec![];
                if prompt.contains("{text}") && text.trim().is_empty() { bail!("say what you want after /{}: {}", g.about.command, g.about.args); }
                // The words themselves, or a file of the project that holds them.
                if prompt.contains("{input}") {
                    let name = text.trim();
                    if name.is_empty() { bail!("write or paste something after /{}: {}", g.about.command, g.about.args); }
                    let said = match self.place(&format!("{name}:1")) {
                        Some((f, _)) => { let t = read_text(&self.root.join(&f))?; sources.push(f); t }
                        None if names_a_file(name) => bail!("there is no file {name} in this project"),
                        None => name.to_string(),
                    };
                    let shown: String = said.chars().take(9000).collect();
                    if shown.len() < said.len() { emit("progress", json!("the text is long: only its first part is read")); }
                    prompt = prompt.replace("{input}", &shown);
                }
                if prompt.contains("{file}") {
                    let (f, _) = self.place(&format!("{}:1", text.trim())).with_context(|| format!("name a source file in this project, such as: /{} src/main.rs", g.about.command))?;
                    let src = read_text(&self.root.join(&f))?;
                    let shown: String = src.lines().enumerate().map(|(i, l)| format!("{} {l}\n", i + 1)).collect::<String>().chars().take(14000).collect();
                    if shown.len() < src.len() { emit("progress", json!("the file is long: only its first part is read")); }
                    prompt = prompt.replace("{file}", &format!("{f}, with line numbers:\n```\n{shown}```"));
                    sources.push(f);
                }
                let words = g.about.model == "words";
                self.load_for(p, !words, emit)?;
                let system = if g.about.system.is_empty() { "You are Fenvyr, a careful assistant that runs on the user's own computer." } else { &g.about.system };
                let (a, u) = if words {
                    // The general model knows many languages, and mixes them when it is not told.
                    let system = format!("{system} Write only in the language of the user's text, and in English if that is not clear.");
                    let model = self.model.as_ref().context("no model is loaded")?;
                    let (a, u) = model.chat_with(&[("system", system), ("user", prompt)], 0.5, 1800, json!({ "chat_template_kwargs": { "enable_thinking": false }, "seed": -1 }), &self.cancel, &mut |t| emit("token", json!(t)))?;
                    (a, json!({ "model": model.name, "tokens": u.tokens, "seconds": u.seconds }))
                } else { self.say(system, prompt, 900, emit)? };
                Ok(json!({ "answer": a, "sources": sources, "usage": u, "as": "ask" }))
            }
            _ => {
                let dir = g.dir.to_string_lossy().replace('\\', "/");
                let argv: Vec<String> = g.about.run.iter().map(|a| a.replace("{plugin}", &dir)).collect();
                let exe = if Path::new(&argv[0]).is_absolute() { PathBuf::from(&argv[0]) } else { crate::proc::which(&argv[0]).with_context(|| format!("the plugin needs {}, which is not installed", argv[0]))? };
                emit("progress", json!(format!("running the plugin {}", g.about.name)));
                let o = crate::proc::run(std::process::Command::new(exe).args(&argv[1..]), &self.root, Some(&json!({ "text": text, "root": self.root }).to_string()), std::time::Duration::from_secs(300))?;
                if o.timed_out { bail!("the plugin took longer than 5 minutes"); }
                if !o.ok { bail!("the plugin failed: {}", o.stderr.trim().chars().take(600).collect::<String>()); }
                Ok(json!({ "answer": o.stdout.trim(), "sources": [], "as": "ask" }))
            }
        }
    }

    /// Instructions from a skill, the request, and the first file of the project it names.
    fn skill(&mut self, r: &skill::Repo, s: &skill::Skill, p: &Value, text: &str, emit: Emit) -> Result<Value> {
        let body = skill::read(r, s, &|m| emit("progress", json!(m)))?;
        // Reading a large project takes a while, so only when the request may name a file of it.
        if text.split_whitespace().any(|w| w.trim_end_matches(['.', ',', '?', '!', ':']).contains(['.', '/', '\\'])) { self.refresh(emit)?; }
        // The general model follows long instructions better than the one for code.
        self.load_for(p, false, emit)?;
        // The laptop this was written on read 27 tokens a second, so a whole long skill would take minutes here.
        let far = self.model.as_ref().is_some_and(|m| m.name.starts_with("cloud/"));
        let (mut prompt, cut) = skill::prompt(&body, text, if far { 30_000 } else { skill::ROOM });
        if cut { emit("progress", json!("the skill is long: only its first part is read")); }
        let mut sources = vec![];
        if let Some((f, _)) = text.split_whitespace().find_map(|w| self.place(&format!("{}:1", w.trim_matches(|c: char| "\"'`(),;".contains(c))))) {
            let src = read_text(&self.root.join(&f))?;
            let shown: String = src.chars().take(if far { 30_000 } else { skill::ROOM }).collect();
            if shown.len() < src.len() { emit("progress", json!(format!("{f} is long: only its first part is read"))); }
            prompt += &format!("\n\n{f}:\n```\n{shown}\n```");
            sources.push(f);
        }
        emit("progress", json!("reading the skill"));
        let m = self.model.as_ref().context("no model is loaded")?;
        let (a, u) = m.chat_with(&[("system", skill::SYSTEM.into()), ("user", prompt)], 0.3, 1200, json!({ "chat_template_kwargs": { "enable_thinking": false } }), &self.cancel, &mut |t| emit("token", json!(t)))?;
        if a.trim().is_empty() { bail!("the model gave no answer to this skill. Say more about what you want, or choose another model"); }
        let u = json!({ "model": m.name, "tokens": u.tokens, "seconds": u.seconds });
        sources.push(if cut { format!("the first part of {}", skill::page(r, s)) } else { skill::page(r, s) });
        Ok(json!({ "answer": a, "sources": sources, "usage": u, "as": "ask" }))
    }

    /// Where a plain sentence should go.
    fn route(&self, text: &str) -> &'static str {
        if let Some(m) = create::wants(text) { return m; }
        let Some(ix) = self.ix.as_ref().filter(|ix| ix.files.iter().any(|f| f.lang.is_code())) else { return "chat" };
        static HERE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"(?i)\b(?:this|my|our|the)\s+(?:\w+\s+)?(?:project|code\w*|repo\w*|app|file|files|function|class|method|module|test|tests|server|bug|error)\b|\bwhere (?:is|are|do|does)\b|\bwhich (?:file|function|class)\b").unwrap());
        if HERE.is_match(text) { return "ask"; }
        // A name from the project, written the way code writes names.
        let named = text.split(|c: char| !(c.is_alphanumeric() || c == '_')).filter(|w| w.len() > 3 && (w.contains('_') || w.chars().skip(1).any(|c| c.is_uppercase()))).any(|w| ix.symbol(w, 1).first().is_some_and(|(s, _)| s.name == w));
        let file = text.split_whitespace().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric())).any(|w| w.contains('.') && ix.files.iter().any(|f| f.path == w || f.path.ends_with(&format!("/{w}"))));
        if named || file { "ask" } else { "chat" }
    }

    fn chat(&mut self, p: &Value, text: &str, emit: Emit) -> Result<Value> {
        self.load_for(p, false, emit)?;
        // The oldest messages are dropped first, so a long talk never overflows the model.
        while self.talk.iter().map(|t| t.1.len()).sum::<usize>() + text.len() > 14_000 && !self.talk.is_empty() { self.talk.remove(0); }
        let mut m: Vec<(&str, String)> = vec![("system", "You are Fenvyr, a friendly assistant that runs entirely on the user's own computer, without the internet. Answer clearly and briefly. You cannot look anything up: if you are not sure of a fact, or it may have changed, say so.".into())];
        m.extend(self.talk.iter().map(|(me, t)| (if *me { "user" } else { "assistant" }, t.clone())));
        m.push(("user", text.into()));
        let model = self.model.as_ref().context("no model is loaded")?;
        let (a, u) = model.chat_with(&m, 0.6, 1200, json!({ "chat_template_kwargs": { "enable_thinking": false }, "seed": -1 }), &self.cancel, &mut |t| emit("token", json!(t)))?;
        self.talk.push((true, text.into()));
        self.talk.push((false, a.clone()));
        Ok(json!({ "answer": a, "sources": [], "usage": json!({ "model": model.name, "tokens": u.tokens, "seconds": u.seconds }) }))
    }

    /// `/edit fox.png make it snow`, or `/edit make it snow` for the newest picture.
    fn picture_in(&self, text: &str) -> Result<(PathBuf, String)> {
        let quoted = text.strip_prefix('"').and_then(|t| t.split_once('"'));
        if let Some((name, wish)) = quoted.or_else(|| text.split_once(' ')) {
            if create::is_picture(Path::new(name)) {
                let p = [self.root.join(name), create::gallery().join(name)].into_iter().find(|p| p.is_file()).with_context(|| format!("there is no picture called {name} here or in {}", create::gallery().display()))?;
                if wish.trim().is_empty() { bail!("say what to change in {name}"); }
                return Ok((p, wish.trim().into()));
            }
        }
        Ok((create::newest_picture().context("there is no picture to edit yet. Make one with /image, or name a file: /edit photo.jpg make it snow")?, text.into()))
    }

    fn image(&mut self, p: &Value, text: &str, from: &[PathBuf], emit: Emit) -> Result<Value> {
        let start = Instant::now();
        let k = create::kit()?;
        // Both models do not fit on a small graphics card at once.
        if self.model.take().is_some() { create::settle(); }
        let size = match from.first() { Some(f) => create::edit_size(f)?, None => create::size(p["shape"].as_str().unwrap_or_else(|| create::shape_in(text)))? };
        let four_k = p["four_k"] == true || (from.is_empty() && regex::Regex::new(r"(?i)\b4k\b").unwrap().is_match(text));
        let seed = p["seed"].as_i64().unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.subsec_nanos() as i64));
        let out = create::name_for(text, "png")?;
        create::draw(&k, &create::Drawing { prompt: text, size, from, seed, four_k }, &out, &self.cancel, &|s| emit("progress", json!(s)))?;
        let (w, h) = create::dimensions(&out)?;
        Ok(json!({ "file": out, "name": out.file_name().map(|n| n.to_string_lossy()), "width": w, "height": h, "seed": seed, "seconds": start.elapsed().as_secs_f64(), "from": from.first(), "as": "image" }))
    }

    fn video(&mut self, p: &Value, text: &str, emit: Emit) -> Result<Value> {
        let start = Instant::now();
        let progress = |s: &str| emit("progress", json!(s));
        let (text, listed) = create::pictures_in(text);
        static LONG: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"(?i)\b(\d{1,2})[\s-]*(?:s|sec|secs|seconds?)\b").unwrap());
        let seconds = p["seconds"].as_f64().or_else(|| LONG.captures(text).and_then(|c| c[1].parse().ok())).unwrap_or(15.0);
        if !(4.0..=60.0).contains(&seconds) { bail!("a video can be 4 to 60 seconds long"); }
        let find = |f: &str| [self.root.join(f), create::gallery().join(f)].into_iter().find(|p| p.is_file()).with_context(|| format!("there is no file called {f}"));
        let music = match p["music"].as_str() { Some(m) => Some(find(m)?), None => None };
        let mut shots = vec![];
        if let Some(list) = p["pictures"].as_str().or(listed) {
            for f in list.split(',').map(|f| f.trim()).filter(|f| !f.is_empty()) { shots.push(create::Shot { picture: find(f)?, caption: String::new() }); }
        } else {
            let k = create::kit()?;
            let n = (seconds / 5.0).round().clamp(2.0, 12.0) as usize;
            self.load_for(p, false, emit)?;
            progress("writing the story");
            let schema = json!({ "type": "object", "properties": { "look": { "type": "string" }, "shots": { "type": "array", "minItems": n, "maxItems": n, "items": { "type": "object", "properties": { "picture": { "type": "string" }, "caption": { "type": "string" } }, "required": ["picture", "caption"] } } }, "required": ["look", "shots"] });
            let ask = format!("Plan a short film of exactly {n} shots about: {text}\n\n\"look\" is one visual style shared by every shot (light, colours, medium), in under 20 words. For each shot, \"picture\" describes one still picture in one or two plain sentences: the subject, the place, the light. Repeat what a character or place looks like in every shot, because each picture is drawn separately. Never ask for writing inside a picture. \"caption\" is what appears on screen: at most 8 words. Together the captions tell a small story with a beginning, a turn and an end.");
            let (a, _) = self.model.as_ref().context("no model is loaded")?.chat_with(&[("user", ask)], 0.7, 1500, json!({ "chat_template_kwargs": { "enable_thinking": false }, "seed": -1, "response_format": { "type": "json_schema", "json_schema": { "name": "film", "schema": schema } } }), &self.cancel, &mut |_| {})?;
            let plan: Value = serde_json::from_str(a.trim()).context("the model did not write a usable plan. Try again, or describe the video in more detail")?;
            self.model = None;
            create::settle();
            let look = plan["look"].as_str().unwrap_or("");
            for (i, s) in plan["shots"].as_array().into_iter().flatten().enumerate() {
                let caption = s["caption"].as_str().unwrap_or("").to_string();
                let out = create::name_for(&format!("{text} shot {}", i + 1).split_whitespace().rev().take(6).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(" "), "png")?;
                create::draw(&k, &create::Drawing { prompt: &format!("{} {look}", s["picture"].as_str().unwrap_or(text)), size: create::size(p["shape"].as_str().unwrap_or_else(|| create::shape_in(text)))?, from: &[], seed: 7 + i as i64, four_k: false }, &out, &self.cancel, &|m| emit("progress", json!(format!("picture {} of {n}: {m}", i + 1))))?;
                emit("shot", json!({ "name": out.file_name().map(|n| n.to_string_lossy()), "caption": caption }));
                shots.push(create::Shot { picture: out, caption: if p["no_captions"] == true { String::new() } else { caption } });
            }
        }
        let out = create::name_for(text, "mp4")?;
        create::film(&shots, seconds, &out, music.as_deref(), &self.cancel, &progress)?;
        Ok(json!({ "file": out, "name": out.file_name().map(|n| n.to_string_lossy()), "video": true, "length": seconds, "shots": shots.iter().map(|s| json!({ "file": s.picture, "caption": s.caption })).collect::<Vec<_>>(), "seconds": start.elapsed().as_secs_f64(), "as": "video" }))
    }

    fn fix(&mut self, p: &Value, text: &str, trusted: bool, emit: Emit) -> Result<Value> {
        let progress = |s: &str| emit("progress", json!(s));
        let methods: Vec<String> = p["methods"].as_str().unwrap_or("").split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
        if let Some(m) = methods.iter().find(|m| !fix::METHODS.contains(&m.as_str())) { bail!("unknown method {m}. Choose from {}", fix::METHODS.join(", ")); }
        let argv: Vec<String> = p["run"].as_str().unwrap_or("").split_whitespace().map(String::from).collect();
        let limit = p["limit"].as_u64().unwrap_or(20) as usize;
        let mut results: Vec<Outcome> = vec![];

        // Find the problem before loading a model, which takes seconds.
        let mut command_output = String::new();
        let mut before = None;
        let mut queue: Vec<Diagnostic> = vec![];
        if !argv.is_empty() {
            if !trusted { bail!("running a command needs trust. Run `trust` in this folder first"); }
            progress(&format!("running {}", argv.join(" ")));
            let o = fix::run_command(&self.root, &argv)?;
            if o.ok { return Ok(json!({ "results": [], "fixed": 0, "total": 0, "message": "the command already passes" })); }
            command_output = format!("{}\n{}", o.stdout, o.stderr);
        } else {
            let place = if p["all"] == true { None } else { Some(self.place(text).with_context(|| match split_place(text) {
                Some((f, _)) => format!("{f} is not a source file in this project"),
                None => "say what to fix: FILE:LINE, --all, or --run \"command\"".into(),
            })?) };
            let r = diag::check(&self.root, self.ix.as_ref().unwrap(), place.as_ref().map(|x| x.0.as_str()), trusted, &progress);
            queue = match &place {
                Some((f, l)) => r.diagnostics.iter().filter(|d| d.file == *f).min_by_key(|d| (d.line.abs_diff(*l), !d.is_error())).filter(|d| d.line.abs_diff(*l) <= 3).cloned().into_iter().collect(),
                None => r.diagnostics.iter().filter(|d| d.is_error()).cloned().collect(),
            };
            if let (Some((f, l)), true) = (&place, queue.is_empty()) { bail!("no checker reports a problem near {f}:{l}. If it fails when it runs, use --run \"command\""); }
            before = Some(r);
        }
        if (!argv.is_empty() || !queue.is_empty()) && p["no_model"] != true && methods.iter().any(|m| m != "compiler") | methods.is_empty() {
            let all_easy = !queue.is_empty() && queue.iter().all(|d| !d.edits.is_empty());
            if !all_easy { if let Err(e) = self.load_model(p, emit) { progress(&format!("no model: {e:#}")); } }
        }

        if !argv.is_empty() {
            let made = fix::backups(&self.root);
            let mut originals: Vec<(String, Vec<u8>)> = vec![];
            let mut passed = false;
            // Each round repairs one failure. Nothing is kept unless the last one passes.
            for round in 0..5 {
                let f = Fixer { root: &self.root, ix: self.ix.as_ref().unwrap(), model: self.model.as_ref(), trusted, cancel: &self.cancel, progress: &progress, methods: methods.clone() };
                let found = f.locate(&command_output).and_then(|mut t| {
                    if let (Some(at), 0) = (p["at"].as_str(), round) { let (file, line) = self.place(at).context("--at needs FILE:LINE inside this project")?; t.file = file; t.line = line; t.text.clear(); }
                    Ok(t)
                });
                let t = match found { Ok(t) => t, Err(e) if round == 0 => return Err(e), Err(_) => break };
                progress(&format!("the failure leads to {}:{}", t.file, t.line));
                if !originals.iter().any(|(f, _)| *f == t.file) { originals.push((t.file.clone(), std::fs::read(self.root.join(&t.file))?)); }
                let o = f.fix(&t, &Goal::Command { argv: argv.clone(), before: f.failure(&command_output) });
                let ok = matches!(&o, Ok(o) if o.fixed);
                let stop = match o { Ok(o) => { results.push(o); None } Err(e) => Some(e) };
                let now = fix::run_command(&self.root, &argv);
                if ok { if let Ok(n) = &now { if n.ok { passed = true; break; } } }
                if !ok || now.is_err() {
                    for (f, old) in &originals { std::fs::write(self.root.join(f), old)?; }
                    for d in fix::backups(&self.root).iter().filter(|d| !made.contains(d)) { let _ = std::fs::remove_dir_all(d); }
                    if let Some(e) = stop { return Err(e); }
                    break;
                }
                let n = now?;
                command_output = format!("{}\n{}", n.stdout, n.stderr);
                self.refresh(emit)?;
            }
            if passed {
                let new: Vec<_> = fix::backups(&self.root).into_iter().filter(|d| !made.contains(d)).collect();
                if new.len() > 1 { fix::merge_backups(&self.root, &originals, &new)?; }
            } else {
                for (f, old) in &originals { std::fs::write(self.root.join(f), old)?; }
                for d in fix::backups(&self.root).iter().filter(|d| !made.contains(d)) { let _ = std::fs::remove_dir_all(d); }
                for r in results.iter_mut().filter(|r| r.fixed) { r.fixed = false; r.note = "This step helped, but the command never passed, so every change was taken back.".into(); }
            }
        } else {
            let mut goal = before;
            let mut done: Vec<(String, String, String)> = vec![];
            while let Some(t) = queue.first().cloned() {
                if results.len() >= limit { break; }
                progress(&format!("{}:{}: {}", t.file, t.line, t.message));
                done.push(t.key());
                let f = Fixer { root: &self.root, ix: self.ix.as_ref().unwrap(), model: self.model.as_ref(), trusted, cancel: &self.cancel, progress: &progress, methods: methods.clone() };
                // Compare like with like: a one-file check against a one-file check.
                let base = if p["all"] == true { diag::check(&self.root, self.ix.as_ref().unwrap(), Some(&t.file), trusted, &|_| {}) } else { goal.take().unwrap_or_default() };
                if !base.diagnostics.iter().any(|d| d.key() == t.key()) { queue.remove(0); continue; }
                let o = f.fix(&t, &Goal::Check(base))?;
                let fixed = o.fixed;
                results.push(o);
                queue.remove(0);
                if fixed && p["all"] == true {
                    // Lines have moved and later errors may have appeared.
                    self.refresh(emit)?;
                    let r = diag::check(&self.root, self.ix.as_ref().unwrap(), None, trusted, &|_| {});
                    queue = r.diagnostics.into_iter().filter(|d| d.is_error() && !done.contains(&d.key())).collect();
                }
            }
        }
        let fixed = results.iter().filter(|r| r.fixed).count();
        Ok(json!({ "total": results.len(), "fixed": fixed, "results": results, "left": queue.len() }))
    }

    fn explain(&mut self, p: &Value, text: &str, emit: Emit) -> Result<Value> {
        let place = self.place(text);
        let (mut frames, mut prompt, lang);
        let docs;
        if let Some((file, line)) = &place {
            let src = read_text(&self.root.join(file))?;
            let lines: Vec<&str> = src.lines().collect();
            let target = lines.get((*line as usize).saturating_sub(1)).copied().with_context(|| format!("{file} has only {} lines", lines.len()))?;
            lang = Lang::from_path(file);
            let from = self.ix.as_ref().unwrap().enclosing(file, *line).map_or(0, |s| s.line as usize - 1).max((*line as usize).saturating_sub(40));
            let to = (*line as usize + 20).min(lines.len());
            frames = json!([{ "file": file, "line": line, "in_project": true, "text": target.trim() }]);
            docs = docs::for_line(target, lang.map(|l| l.name()));
            prompt = format!("From {file}:\n```{}\n{}\n```\n\nExplain what line {line} does and why it is there:\n`{}`", lang.map_or("", |l| l.name()), lines[from..to].join("\n"), target.trim());
        } else {
            let f = diag::trace(&self.root, self.ix.as_ref().unwrap(), text);
            lang = f.iter().find(|f| f.in_project).and_then(|f| Lang::from_path(&f.file));
            docs = docs::beside_code(text, lang.map(|l| l.name()));
            prompt = format!("Explain this. If it is an error, give the cause and the fix. If it is code, say what it does.\n```\n{}\n```\n", text.chars().take(3000).collect::<String>());
            for x in f.iter().filter(|f| f.in_project).take(3) {
                let src = read_text(&self.root.join(&x.file)).unwrap_or_default();
                let a = (x.line as usize).saturating_sub(8);
                prompt += &format!("\n{} from line {}:\n```\n{}\n```\n", x.file, a + 1, src.lines().skip(a).take(14).collect::<Vec<_>>().join("\n"));
            }
            frames = json!(f);
        }
        for d in docs.iter().take(2) { prompt += &format!("\nFrom the offline documentation ({}):\n{}\n", d.source, d.body.chars().take(900).collect::<String>()); }
        if frames.is_null() { frames = json!([]); }
        let mut out = json!({ "frames": frames, "docs": docs, "answer": "" });
        // What is known for certain is shown first, before the model says anything.
        emit("facts", json!({ "frames": out["frames"], "docs": out["docs"] }));
        if p["no_model"] == true { return Ok(out); }
        if let Err(e) = self.load_model(p, emit) { emit("progress", json!(format!("{e:#}"))); return Ok(out); }
        let (a, u) = self.say("You explain code to a developer. Use at most four short sentences. Say what happens and why, using only the code and documentation given. Do not rewrite the code. If you are not sure, say so.", prompt, 260, emit)?;
        out["answer"] = json!(a);
        out["usage"] = u;
        Ok(out)
    }

    fn ask(&mut self, p: &Value, text: &str, emit: Emit) -> Result<Value> {
        let ix = self.ix.as_ref().unwrap();
        let (mut ctx, mut sources) = (String::new(), vec![]);
        for h in ix.search(&self.root, text, 8) {
            let src = read_text(&self.root.join(&h.file)).unwrap_or_default();
            let a = ix.enclosing(&h.file, h.line).map(|s| s.line).filter(|l| h.line - l < 15).unwrap_or(h.line.saturating_sub(5)).saturating_sub(1);
            let part: Vec<&str> = src.lines().skip(a as usize).take(30).collect();
            if ctx.len() + part.iter().map(|l| l.len()).sum::<usize>() > 12000 { break; }
            ctx += &format!("--- {} from line {}\n{}\n", h.file, a + 1, part.join("\n"));
            sources.push(format!("{}:{}", h.file, h.line));
        }
        for d in docs::beside_code(text, None).iter().take(2) {
            ctx += &format!("--- offline documentation: {} ({})\n{}\n", d.title, d.source, d.body.chars().take(1200).collect::<String>());
            sources.push(d.source.clone());
        }
        let langs = self.stats.as_ref().map(|s| s.languages.iter().take(3).map(|l| l.0.as_str()).collect::<Vec<_>>().join(", ")).unwrap_or_default();
        self.load_model(p, emit)?;
        emit("sources", json!(sources));
        let (a, u) = self.say("You are Fenvyr, a coding assistant that runs on the user's own computer. Answer from the project files you are given. Name files and lines. If the answer is not in them, say so and do not invent files or functions.", format!("{ctx}\nThis project is written in {langs}. Any code you show must be in the language of the file it belongs to.\nQuestion: {text}\nAnswer in a few short paragraphs."), 700, emit)?;
        Ok(json!({ "answer": a, "sources": sources, "usage": u }))
    }

    fn say(&self, system: &str, prompt: String, max: usize, emit: Emit) -> Result<(String, Value)> {
        let m = self.model.as_ref().context("no model is loaded")?;
        let (a, u) = m.chat(&[("system", system.into()), ("user", prompt)], 0.1, max, &self.cancel, &mut |t| emit("token", json!(t)))?;
        Ok((a, json!({ "model": m.name, "tokens": u.tokens, "seconds": u.seconds })))
    }
}

/// Reads FILE:LINE, and FILE:LINE:COLUMN as the list of errors prints it.
fn split_place(s: &str) -> Option<(String, u32)> {
    let (f, l) = s.trim().rsplit_once(':')?;
    let l: u32 = l.parse().ok()?;
    let (f, l) = f.rsplit_once(':').and_then(|(f, n)| Some((f, n.parse().ok()?))).unwrap_or((f, l));
    Some((f.replace('\\', "/").trim_start_matches("./").to_string(), l))
}

pub fn serve(mut engine: Engine) -> Result<()> {
    let cancel = engine.cancel.clone();
    let out = Arc::new(Mutex::new(std::io::stdout()));
    let write = { let out = out.clone(); move |v: Value| { let mut o = out.lock().unwrap(); let _ = writeln!(o, "{v}"); let _ = o.flush(); } };
    let also = write.clone();
    let (tx, rx) = std::sync::mpsc::channel::<Value>();
    // Reading on its own thread lets "cancel" arrive while a call is running.
    let stop = cancel.clone();
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(|l| l.ok()) {
            match serde_json::from_str::<Value>(&line) {
                Ok(v) if v["method"] == "cancel" => stop.store(true, Ordering::Relaxed),
                // Answered beside the work, so that you can watch the computer while a model runs.
                Ok(v) if v["method"] == "watchdog" => {
                    let write = also.clone();
                    std::thread::spawn(move || write(match watchdog::command(v["params"]["text"].as_str().unwrap_or("").trim()) {
                        Ok(mut r) => { r["as"] = json!("watchdog"); json!({ "id": v["id"], "result": r }) }
                        Err(e) => json!({ "id": v["id"], "error": format!("{e:#}") }),
                    }));
                }
                Ok(v) => { if tx.send(v).is_err() { break; } }
                Err(e) => { let _ = tx.send(json!({ "id": null, "bad": e.to_string() })); }
            }
        }
        stop.store(true, Ordering::Relaxed);
    });
    for req in rx {
        cancel.store(false, Ordering::Relaxed);
        let id = req["id"].clone();
        if let Some(b) = req["bad"].as_str() { write(json!({ "id": id, "error": format!("that is not valid JSON: {b}") })); continue; }
        let emit = |e: &str, v: Value| write(json!({ "id": id, "event": e, "data": v }));
        // One bad file must not end the session.
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| engine.call(req["method"].as_str().unwrap_or(""), &req["params"], &emit)));
        match r {
            Ok(Ok(v)) => write(json!({ "id": id, "result": v })),
            Ok(Err(e)) => write(json!({ "id": id, "error": format!("{e:#}") })),
            Err(_) => { engine.ix = None; write(json!({ "id": id, "error": "the engine hit a bug on this request. It is still running" })) }
        }
    }
    Ok(())
}

/// One word with an ending, such as notes.md, is meant as a file and not as a text.
fn names_a_file(s: &str) -> bool {
    !s.contains(char::is_whitespace) && s.rsplit_once('.').is_some_and(|(a, e)| !a.is_empty() && (1..=5).contains(&e.len()) && e.chars().all(|c| c.is_ascii_alphanumeric()))
}

#[cfg(test)]
mod tests {
    #[test] fn a_missing_file_is_not_a_text() {
        for f in ["notes.md", "src/about.html", "a.b.txt"] { assert!(super::names_a_file(f), "{f}"); }
        for t in ["bread", "We sell rye.", "Read notes.md", "Hello!", ".env", "wait..."] { assert!(!super::names_a_file(t), "{t}"); }
    }
    use super::*;
    #[test] fn a_place_can_have_a_column() {
        for s in ["web/a.js:2", "web/a.js:2:22", " ./web\\a.js:2:1 "] { assert_eq!(split_place(s), Some(("web/a.js".into(), 2)), "{s}"); }
        for s in ["a.js", "a.js:x", "why does it fail?"] { assert_eq!(split_place(s), None, "{s}"); }
    }
}
