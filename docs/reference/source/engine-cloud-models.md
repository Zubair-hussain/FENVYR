# models in engine/src/cloud.rs

[Documentation](../README.md) · Source reference

The cloud models that can be used now: none without a key.

## Signature

```
pub fn models() -> Value
```

## Source

```
pub fn models() -> Value {
    if account().is_none() { return json!([]); }
    MODELS.iter().map(|(name, about)| json!({ "name": name, "about": about })).collect()
}
```

## Called from

- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/cloud.rs, lines 45 to 48](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs#L45-L48)

## See also

- [engine/src/cloud.rs](../source/engine-cloud.md)
