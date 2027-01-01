# undo in engine/src/fix.rs

[Documentation](../README.md) · Source reference

Takes back the newest fix, unless the file was edited since.

## Signature

```
pub fn undo(root: &Path) -> Result<Vec<String>>
```

## Source

```
pub fn undo(root: &Path) -> Result<Vec<String>> {
    let dir = backups(root).pop().context("there is no fix to undo")?;
    let list: Vec<Saved> = serde_json::from_slice(&std::fs::read(dir.join("files.json"))?)?;
    for s in &list {
        if std::fs::read(root.join(&s.file)).map(|b| hash(&b)).ok() != Some(s.after) { bail!("{} was edited after the fix, so it was left alone. The old version is in {}", s.file, dir.display()); }
    }
    Backup { dir }.restore(root)
}
```

[engine/src/fix.rs, lines 437 to 444](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L437-L444)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
