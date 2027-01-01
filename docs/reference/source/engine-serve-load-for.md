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
        let usual = best(code);
        let file = if want.is_empty() { usual.as_ref() } else { all.iter().find(|m| m.name == want).or_else(|| all.iter().find(|m| m.name.contains(want))) };
        let file = file.with_context(|| if all.is_empty() { "no model is installed. Put a .gguf file in ~/.fenvyr/models".to_string() } else { format!("no installed model matches {want}") })?;
        if self.model.as_ref().is_some_and(|m| m.name == file.name) { return Ok(()); }
        self.model = None;
        self.model = Some(Model::start(file, &|s| emit("progress", json!(s)))?);
        Ok(())
    }
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/serve.rs, lines 45 to 55](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs#L45-L55)

## See also

- [engine/src/serve.rs](../source/engine-serve.md)
