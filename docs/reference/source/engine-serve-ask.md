# ask in engine/src/serve.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn ask(&mut self, p: &Value, text: &str, emit: Emit) -> Result<Value>
```

## Source

```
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
```

[engine/src/serve.rs, lines 468 to 488](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs#L468-L488)

## See also

- [engine/src/serve.rs](../source/engine-serve.md)
