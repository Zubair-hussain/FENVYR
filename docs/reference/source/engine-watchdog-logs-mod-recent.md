# recent in engine/src/watchdog/logs/mod.rs

[Documentation](../README.md) · Source reference

The newest entries, newest first.

## Signature

```
pub fn recent(n: usize) -> Vec<Value>
```

## Source

```
pub fn recent(n: usize) -> Vec<Value> {
    std::fs::read_to_string(file()).unwrap_or_default().lines().rev().filter_map(|l| serde_json::from_str(l).ok()).take(n).collect()
}
```

## Called from

- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/logs/mod.rs, lines 54 to 56](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/logs/mod.rs#L54-L56)

## See also

- [engine/src/watchdog/logs/mod.rs](../source/engine-watchdog-logs-mod.md)
