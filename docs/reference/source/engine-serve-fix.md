# fix in engine/src/serve.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn fix(&mut self, p: &Value, text: &str, trusted: bool, emit: Emit) -> Result<Value>
```

## Source

```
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
// … 39 more lines
```

[engine/src/serve.rs, lines 329 to 427](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs#L329-L427)

## See also

- [engine/src/serve.rs](../source/engine-serve.md)
