# read in engine/src/watchdog/limits.rs

[Documentation](../README.md) · Source reference

A limit that is missing, damaged or unsafe never switches the watchdog off.

## Signature

```
pub fn read(text: &str) -> Limits
```

## Source

```
    pub fn read(text: &str) -> Limits { serde_json::from_str::<Limits>(text).unwrap_or_default().safe() }
```

[engine/src/watchdog/limits.rs, lines 29 to 29](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/limits.rs#L29-L29)

## See also

- [engine/src/watchdog/limits.rs](../source/engine-watchdog-limits.md)
