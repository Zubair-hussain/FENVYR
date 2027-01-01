# fix in engine/src/fix.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn fix(&self, target: &Diagnostic, goal: &Goal) -> Result<Outcome>
```

## Source

```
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
```

[engine/src/fix.rs, lines 70 to 111](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L70-L111)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
