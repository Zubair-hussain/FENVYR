# plugin in engine/src/serve.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn plugin(&mut self, g: &plugin::Plugin, p: &Value, text: &str, start: Instant, emit: Emit) -> Result<Value>
```

## Source

````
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
// … 6 more lines
````

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/serve.rs, lines 144 to 209](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs#L144-L209)

## See also

- [engine/src/serve.rs](../source/engine-serve.md)
