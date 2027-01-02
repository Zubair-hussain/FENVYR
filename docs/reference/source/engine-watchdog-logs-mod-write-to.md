# write_to in engine/src/watchdog/logs/mod.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn write_to(dir: &Path, e: Entry, most: u64) -> std::io::Result<()>
```

## Source

```
fn write_to(dir: &Path, e: Entry, most: u64) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    #[cfg(unix)]
    { use std::os::unix::fs::PermissionsExt; std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?; }
    let f = dir.join("watchdog.log");
    if f.metadata().is_ok_and(|m| m.len() > most) { std::fs::rename(&f, dir.join("watchdog.old.log"))?; }
    let mut v = serde_json::to_value(e)?;
    v["at"] = date(SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())).into();
    // One write for the whole line, so two engines cannot mix theirs.
    std::fs::OpenOptions::new().create(true).append(true).open(&f)?.write_all(format!("{v}\n").as_bytes())
}
```

## Called from

- [engine/src/watchdog/logs/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/logs/mod.rs)

[engine/src/watchdog/logs/mod.rs, lines 41 to 51](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/logs/mod.rs#L41-L51)

## See also

- [engine/src/watchdog/logs/mod.rs](../source/engine-watchdog-logs-mod.md)
