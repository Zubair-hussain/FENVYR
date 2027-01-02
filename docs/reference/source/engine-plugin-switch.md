# switch in engine/src/plugin.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn switch(name: &str, on: bool) -> Result<()>
```

## Source

```
pub fn switch(name: &str, on: bool) -> Result<()> {
    if !all().iter().any(|p| p.about.name == name) { bail!("no plugin is called {name}"); }
    let mut o = off();
    o.retain(|n| n != name);
    if !on { o.push(name.into()); }
    std::fs::create_dir_all(app_dir())?;
    std::fs::write(off_file(), serde_json::to_vec(&o)?)?;
    Ok(())
}
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/plugin.rs, lines 137 to 145](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/plugin.rs#L137-L145)

## See also

- [engine/src/plugin.rs](../source/engine-plugin.md)
