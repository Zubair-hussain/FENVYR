# add in engine/src/plugin.rs

[Documentation](../README.md) · Source reference

Installs a copy, so later changes to the original do not take effect unseen.

## Signature

```
pub fn add(from: &Path) -> Result<Plugin>
```

## Source

```
pub fn add(from: &Path) -> Result<Plugin> {
    let p = read(from)?;
    if let Some(q) = all().iter().find(|q| q.about.name == p.about.name || q.about.command == p.about.command) {
        bail!("{} is already installed{}", q.about.name, if q.bundled { " with Fenvyr" } else { ". Remove it first" });
    }
    let to = dir().join(&p.about.name);
    if to.exists() { std::fs::remove_dir_all(&to)?; }
    let mut bytes = 0;
    for e in ignore::WalkBuilder::new(from).follow_links(false).build().flatten().filter(|e| e.file_type().is_some_and(|t| t.is_file())) {
        bytes += e.metadata().map_or(0, |m| m.len());
        if bytes > 50_000_000 { let _ = std::fs::remove_dir_all(&to); bail!("the plugin is larger than 50 MB"); }
        let t = to.join(e.path().strip_prefix(from)?);
        std::fs::create_dir_all(t.parent().unwrap())?;
        std::fs::copy(e.path(), t)?;
    }
    read(&to)
}
```

[engine/src/plugin.rs, lines 112 to 128](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/plugin.rs#L112-L128)

## See also

- [engine/src/plugin.rs](../source/engine-plugin.md)
