# load in engine/src/watchdog/limits.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn load() -> Limits
```

## Source

```
    pub fn load() -> Limits { Limits::read(&std::fs::read_to_string(file()).unwrap_or_default()) }
```

[engine/src/watchdog/limits.rs, lines 31 to 31](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/limits.rs#L31-L31)

## See also

- [engine/src/watchdog/limits.rs](../source/engine-watchdog-limits.md)
