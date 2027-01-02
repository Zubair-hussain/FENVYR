# chat in engine/src/serve.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn chat(&mut self, p: &Value, text: &str, emit: Emit) -> Result<Value>
```

## Source

```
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
```

[engine/src/serve.rs, lines 251 to 263](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs#L251-L263)

## See also

- [engine/src/serve.rs](../source/engine-serve.md)
