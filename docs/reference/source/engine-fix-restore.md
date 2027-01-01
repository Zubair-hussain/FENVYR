# restore in engine/src/fix.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn restore(self, root: &Path) -> Result<Vec<String>>
```

## Source

```
    fn restore(self, root: &Path) -> Result<Vec<String>> {
        let list: Vec<Saved> = serde_json::from_slice(&std::fs::read(self.dir.join("files.json"))?)?;
        for (i, s) in list.iter().enumerate() {
            std::fs::write(root.join(&s.file), std::fs::read(self.dir.join(i.to_string()))?).with_context(|| format!("could not restore {}. The original is in {}", s.file, self.dir.display()))?;
        }
        std::fs::remove_dir_all(&self.dir)?;
        Ok(list.into_iter().map(|s| s.file).collect())
    }
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)

[engine/src/fix.rs, lines 426 to 433](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs#L426-L433)

## See also

- [engine/src/fix.rs](../source/engine-fix.md)
