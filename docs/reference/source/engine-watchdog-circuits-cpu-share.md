# share in engine/src/watchdog/circuits/cpu.rs

[Documentation](../README.md) · Source reference

The share Fenvyr and its programs may use now: what the others leave below the limit.

## Signature

```
pub fn share(limit: u32, others: u32, hot: bool) -> u32
```

## Source

```
pub fn share(limit: u32, others: u32, hot: bool) -> u32 {
    let limit = if hot { limit / 2 } else { limit };
    limit.saturating_sub(others).clamp(LEAST.min(limit), limit)
}
```

## Called from

- [engine/src/watchdog/circuits/cpu.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/cpu.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/circuits/cpu.rs, lines 17 to 20](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/cpu.rs#L17-L20)

## See also

- [engine/src/watchdog/circuits/cpu.rs](../source/engine-watchdog-circuits-cpu.md)
