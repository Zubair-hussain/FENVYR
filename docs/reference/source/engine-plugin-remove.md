# remove in engine/src/plugin.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn remove(name: &str) -> Result<()>
```

## Source

```
pub fn remove(name: &str) -> Result<()> {
    let p = all().into_iter().find(|p| p.about.name == name).with_context(|| format!("no plugin is called {name}"))?;
    if p.bundled { bail!("{name} comes with Fenvyr. Switch it off with: plugin off {name}"); }
    std::fs::remove_dir_all(dir().join(&p.about.name))?;
    Ok(())
}
```

## Called from

- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)
- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/main.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/main.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/plugin.rs, lines 130 to 135](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/plugin.rs#L130-L135)

## See also

- [engine/src/plugin.rs](../source/engine-plugin.md)
