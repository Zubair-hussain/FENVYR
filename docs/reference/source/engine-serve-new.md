# new in engine/src/serve.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn new(root: &str, cancel: Arc<AtomicBool>) -> Result<Engine>
```

## Source

```
    pub fn new(root: &str, cancel: Arc<AtomicBool>) -> Result<Engine> {
        let p = std::fs::canonicalize(root).with_context(|| format!("the folder {root} does not exist"))?;
        // Compilers do not accept Windows' \\?\ paths.
        let s = p.to_string_lossy();
        let root = if let Some(r) = s.strip_prefix(r"\\?\").filter(|r| r.as_bytes().get(1) == Some(&b':')) { PathBuf::from(r) } else { p.clone() };
        if !root.is_dir() { bail!("{} is not a folder", root.display()); }
        Ok(Engine { root, ix: None, stats: None, model: None, cancel, talk: vec![] })
    }
```

[engine/src/serve.rs, lines 28 to 35](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs#L28-L35)

## See also

- [engine/src/serve.rs](../source/engine-serve.md)
