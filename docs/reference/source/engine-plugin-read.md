# read in engine/src/plugin.rs

[Documentation](../README.md) · Source reference

Reads and checks one plugin folder.

## Signature

```
pub fn read(from: &Path) -> Result<Plugin>
```

## Source

```
pub fn read(from: &Path) -> Result<Plugin> {
    let text = std::fs::read_to_string(from.join("plugin.json")).with_context(|| format!("there is no plugin.json in {}", from.display()))?;
    let about: Manifest = serde_json::from_str(&text).context("plugin.json is not valid")?;
    check(&about)?;
    let mut rules_json = String::new();
    if about.kind == "audit" {
        if Path::new(&about.rules).components().count() != 1 || about.rules.contains("..") { bail!("\"rules\" must be a file in the plugin's own folder"); }
        rules_json = std::fs::read_to_string(from.join(&about.rules)).with_context(|| format!("cannot read {}", about.rules))?;
        crate::audit::compile(&crate::audit::parse(&rules_json)?)?;
    }
    Ok(Plugin { about, bundled: false, on: true, dir: from.to_path_buf(), rules_json })
}
```

[engine/src/plugin.rs, lines 82 to 93](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/plugin.rs#L82-L93)

## See also

- [engine/src/plugin.rs](../source/engine-plugin.md)
