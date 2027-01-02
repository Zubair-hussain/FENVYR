# call in engine/src/serve.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn call(&mut self, method: &str, p: &Value, emit: Emit) -> Result<Value>
```

## Source

```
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
// … 14 more lines
```

[engine/src/serve.rs, lines 69 to 142](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs#L69-L142)

## See also

- [engine/src/serve.rs](../source/engine-serve.md)
