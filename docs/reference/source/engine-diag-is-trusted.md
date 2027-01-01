# is_trusted in engine/src/diag.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn is_trusted(root: &Path) -> bool
```

## Source

```
pub fn is_trusted(root: &Path) -> bool {
    let list: Vec<String> = std::fs::read(trust_file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    list.contains(&canonical(root))
}
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/diag.rs, lines 58 to 61](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs#L58-L61)

## See also

- [engine/src/diag.rs](../source/engine-diag.md)
