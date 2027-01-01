# save in engine/src/index.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn save(&self, root: &Path) -> Result<()>
```

## Source

```
    fn save(&self, root: &Path) -> Result<()> {
        let dir = state_dir(root)?;
        let tmp = dir.join(format!("index.{}.tmp", std::process::id()));
        std::fs::write(&tmp, postcard::to_stdvec(self)?).context("cannot write the index (is the disk full?)")?;
        std::fs::rename(&tmp, index_path(root))?;
        Ok(())
    }
```

[engine/src/index.rs, lines 276 to 282](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs#L276-L282)

## See also

- [engine/src/index.rs](../source/engine-index.md)
