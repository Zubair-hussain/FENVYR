# explain in engine/src/serve.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn explain(&mut self, p: &Value, text: &str, emit: Emit) -> Result<Value>
```

## Source

````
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
````

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/serve.rs, lines 429 to 466](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs#L429-L466)

## See also

- [engine/src/serve.rs](../source/engine-serve.md)
