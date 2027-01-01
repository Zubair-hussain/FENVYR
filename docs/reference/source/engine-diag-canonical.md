# canonical in engine/src/diag.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn canonical(root: &Path) -> String
```

## Source

```
fn canonical(root: &Path) -> String { std::fs::canonicalize(root).unwrap_or_else(|_| root.into()).to_string_lossy().into_owned() }
```

## Called from

- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)

[engine/src/diag.rs, lines 57 to 57](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs#L57-L57)

## See also

- [engine/src/diag.rs](../source/engine-diag.md)
