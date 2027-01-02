# off in engine/src/plugin.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn off() -> Vec<String>
```

## Source

```
fn off() -> Vec<String> { std::fs::read(off_file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
```

[engine/src/plugin.rs, lines 64 to 64](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/plugin.rs#L64-L64)

## See also

- [engine/src/plugin.rs](../source/engine-plugin.md)
