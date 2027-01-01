# set_trusted in engine/src/diag.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn set_trusted(root: &Path, yes: bool) -> Result<()>
```

## Source

```
pub fn set_trusted(root: &Path, yes: bool) -> Result<()> {
    let mut list: Vec<String> = std::fs::read(trust_file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let me = canonical(root);
    list.retain(|p| *p != me);
    if yes { list.push(me); }
    std::fs::create_dir_all(app_dir())?;
    std::fs::write(trust_file(), serde_json::to_vec_pretty(&list)?)?;
    Ok(())
}
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/diag.rs, lines 62 to 70](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs#L62-L70)

## See also

- [engine/src/diag.rs](../source/engine-diag.md)
