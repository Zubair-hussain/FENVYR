# all in engine/src/plugin.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn all() -> Vec<Plugin>
```

## Source

```
pub fn all() -> Vec<Plugin> {
    let off = off();
    let mut v: Vec<Plugin> = BUNDLED.iter().map(|(m, r)| Plugin { about: serde_json::from_str(m).expect("bundled plugin"), bundled: true, on: true, dir: PathBuf::new(), rules_json: r.to_string() }).collect();
    let mut own: Vec<Plugin> = std::fs::read_dir(dir()).into_iter().flatten().flatten().filter(|e| e.path().is_dir()).filter_map(|e| read(&e.path()).ok()).collect();
    own.sort_by(|a, b| a.about.name.cmp(&b.about.name));
    for p in own { if !v.iter().any(|q| q.about.name == p.about.name || q.about.command == p.about.command) { v.push(p); } }
    for p in &mut v { p.on = !off.contains(&p.about.name); }
    v
}
```

[engine/src/plugin.rs, lines 95 to 103](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/plugin.rs#L95-L103)

## See also

- [engine/src/plugin.rs](../source/engine-plugin.md)
