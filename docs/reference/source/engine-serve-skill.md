# skill in engine/src/serve.rs

[Documentation](../README.md) · Source reference

Instructions from a skill, the request, and the first file of the project it names.

## Signature

```
fn skill(&mut self, r: &skill::Repo, s: &skill::Skill, p: &Value, text: &str, emit: Emit) -> Result<Value>
```

## Source

````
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
````

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/serve.rs, lines 212 to 237](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs#L212-L237)

## See also

- [engine/src/serve.rs](../source/engine-serve.md)
