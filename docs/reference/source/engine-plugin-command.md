# command in engine/src/plugin.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn command(name: &str) -> Result<Plugin>
```

## Source

```
pub fn command(name: &str) -> Result<Plugin> {
    let p = all().into_iter().find(|p| p.about.command == name).with_context(|| format!("unknown command {name}"))?;
    if !p.on { bail!("the plugin {0} is switched off. Switch it on with: plugin on {0}", p.about.name); }
    Ok(p)
}
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/plugin.rs, lines 87 to 91](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/plugin.rs#L87-L91)

## See also

- [engine/src/plugin.rs](../source/engine-plugin.md)
