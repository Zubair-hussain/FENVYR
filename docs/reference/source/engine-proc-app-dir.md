# app_dir in engine/src/proc.rs

[Documentation](../README.md) · Source reference

Settings and models. FENVYR_HOME overrides the default ~/.fenvyr.

## Signature

```
pub fn app_dir() -> PathBuf
```

## Source

```
pub fn app_dir() -> PathBuf {
    std::env::var_os("FENVYR_HOME").map(PathBuf::from).or_else(|| home().map(|h| h.join(".fenvyr"))).unwrap_or_else(|| ".fenvyr-home".into())
}
```

## Called from

- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)
- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)
- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)
- [engine/src/plugin.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/plugin.rs)
- [engine/src/proc.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs)
- [engine/src/skill.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/skill.rs)
- [engine/src/watchdog/limits.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/limits.rs)

[engine/src/proc.rs, lines 35 to 37](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs#L35-L37)

## See also

- [engine/src/proc.rs](../source/engine-proc.md)
