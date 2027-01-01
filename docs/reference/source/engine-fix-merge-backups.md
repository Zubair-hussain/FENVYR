# merge_backups in engine/src/fix.rs

[Documentation](../README.md) · Source reference

Makes several steps one undoable change.

## Signature

```
pub fn merge_backups(root: &Path, originals: &[(String, Vec<u8>)], since: &[std::path::PathBuf]) -> Result<()>
```

## Source

```
pub fn merge_backups(root: &Path, originals: &[(String, Vec<u8>)], since: &[std::path::PathBuf]) -> Result<()> {
    let changes = originals.iter().map(|(f, old)| Ok((f.clone(), old.clone(), std::fs::read(root.join(f))?))).collect::<Result<Vec<_>>>()?;
    Backup::save(root, &changes)?;
    for d in since { let _ = std::fs::remove_dir_all(d); }
    Ok(())
}
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/fix.rs, lines 303 to 308](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L303-L308)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
