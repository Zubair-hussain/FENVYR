# load_for in engine/src/serve.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn load_for(&mut self, p: &Value, code: bool, emit: Emit) -> Result<()>
```

## Source

```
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
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/serve.rs, lines 46 to 60](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs#L46-L60)

## See also

- [engine/src/serve.rs](../source/engine-serve.md)
