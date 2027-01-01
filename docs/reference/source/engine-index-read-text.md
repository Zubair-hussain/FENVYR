# read_text in engine/src/index.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn read_text(p: &Path) -> std::io::Result<String>
```

## Source

```
pub fn read_text(p: &Path) -> std::io::Result<String> {
    Ok(String::from_utf8_lossy(&std::fs::read(p)?).into_owned())
}
```

## Called from

- [engine/src/audit.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs)
- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)
- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/index.rs, lines 421 to 423](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L421-L423)

## See also

- [engine/src/index.rs](../source/engine-index.md)
