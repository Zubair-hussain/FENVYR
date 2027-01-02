# piece in engine/src/model.rs

[Documentation](../README.md) · Source reference

The next words of an answer. A server that fails in the middle says so here.

## Signature

```
fn piece(data: &str) -> Result<Option<String>>
```

## Source

```
fn piece(data: &str) -> Result<Option<String>> {
    let v: Value = serde_json::from_str(data).unwrap_or_default();
    if !v["error"].is_null() { bail!("the model could not answer ({}). Other programs may be using the graphics card: close some, or set FENVYR_GPU_LAYERS=0", v["error"]["message"].as_str().unwrap_or("unknown reason").trim_end_matches('.')); }
    Ok(v["choices"][0]["delta"]["content"].as_str().map(String::from))
}
```

## Called from

- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)

[engine/src/model.rs, lines 142 to 146](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs#L142-L146)

## See also

- [engine/src/model.rs](../source/engine-model.md)
