# save in engine/src/watchdog/limits.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn save(&self) -> Result<()>
```

## Source

```
    pub fn save(&self) -> Result<()> {
        std::fs::create_dir_all(app_dir())?;
        std::fs::write(file(), serde_json::to_string_pretty(self)?).context("the limits could not be saved")
    }
```

[engine/src/watchdog/limits.rs, lines 58 to 61](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/limits.rs#L58-L61)

## See also

- [engine/src/watchdog/limits.rs](../source/engine-watchdog-limits.md)
