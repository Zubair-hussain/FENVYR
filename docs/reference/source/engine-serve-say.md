# say in engine/src/serve.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn say(&self, system: &str, prompt: String, max: usize, emit: Emit) -> Result<(String, Value)>
```

## Source

```
    fn say(&self, system: &str, prompt: String, max: usize, emit: Emit) -> Result<(String, Value)> {
        let m = self.model.as_ref().context("no model is loaded")?;
        let (a, u) = m.chat(&[("system", system.into()), ("user", prompt)], 0.1, max, &self.cancel, &mut |t| emit("token", json!(t)))?;
        Ok((a, json!({ "model": m.name, "tokens": u.tokens, "seconds": u.seconds })))
    }
```

[engine/src/serve.rs, lines 490 to 494](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs#L490-L494)

## See also

- [engine/src/serve.rs](../source/engine-serve.md)
