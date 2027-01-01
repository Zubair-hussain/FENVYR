# save in engine/src/fix.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn save(root: &Path, changes: &[(String, Vec<u8>, Vec<u8>)]) -> Result<Backup>
```

## Source

```
    fn save(root: &Path, changes: &[(String, Vec<u8>, Vec<u8>)]) -> Result<Backup> {
        let base = state_dir(root)?.join("backups");
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos();
        let dir = base.join(format!("{now:030}"));
        std::fs::create_dir_all(&dir)?;
        for (i, (_, old, _)) in changes.iter().enumerate() { std::fs::write(dir.join(i.to_string()), old)?; }
        let list: Vec<Saved> = changes.iter().map(|(f, _, new)| Saved { file: f.clone(), after: hash(new) }).collect();
        std::fs::write(dir.join("files.json"), serde_json::to_vec(&list)?)?;
        Ok(Backup { dir })
    }
```

[engine/src/fix.rs, lines 416 to 425](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L416-L425)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
