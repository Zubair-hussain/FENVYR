# state_dir in engine/src/index.rs

[Documentation](../README.md) · Source reference

Creates `.fenvyr/` with a .gitignore, so the index is never committed.

## Signature

```
pub fn state_dir(root: &Path) -> Result<PathBuf>
```

## Source

```
pub fn state_dir(root: &Path) -> Result<PathBuf> {
    let d = root.join(".fenvyr");
    std::fs::create_dir_all(&d).with_context(|| format!("cannot create {}", d.display()))?;
    let gi = d.join(".gitignore");
    if !gi.exists() { std::fs::write(gi, "*\n")?; }
    Ok(d)
}
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)

[engine/src/index.rs, lines 177 to 183](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L177-L183)

## See also

- [engine/src/index.rs](../source/engine-index.md)
