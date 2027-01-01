# backups in engine/src/fix.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn backups(root: &Path) -> Vec<std::path::PathBuf>
```

## Source

```
pub fn backups(root: &Path) -> Vec<std::path::PathBuf> {
    let mut v: Vec<_> = std::fs::read_dir(root.join(".fenvyr/backups")).into_iter().flatten().flatten().map(|e| e.path()).collect();
    v.sort();
    v
}
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/fix.rs, lines 310 to 314](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L310-L314)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
