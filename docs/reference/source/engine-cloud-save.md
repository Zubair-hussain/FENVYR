# save in engine/src/cloud.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn save(&self) -> Result<()>
```

## Source

```
    fn save(&self) -> Result<()> {
        std::fs::create_dir_all(app_dir())?;
        let mut o = std::fs::OpenOptions::new();
        o.create(true).write(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
        o.open(file())?.write_all(serde_json::to_string_pretty(self)?.as_bytes()).context("the key could not be saved")
    }
```

[engine/src/cloud.rs, lines 78 to 85](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs#L78-L85)

## See also

- [engine/src/cloud.rs](../source/engine-cloud.md)
