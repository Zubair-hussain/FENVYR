# judge in engine/src/watchdog/circuits/memory.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn judge(r: &Reading) -> (State, String)
```

## Source

```
pub fn judge(r: &Reading) -> (State, String) {
    let Some(free) = r.memory_free else { return not_measured("the free memory is not known here") };
    (if free < LEAST { State::Open } else { State::Ok }, format!("{free}% free, stopped below {LEAST}%"))
}
```

## Called from

- [engine/src/watchdog/circuits/battery.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/battery.rs)
- [engine/src/watchdog/circuits/disk.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/disk.rs)
- [engine/src/watchdog/circuits/heat.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/heat.rs)
- [engine/src/watchdog/circuits/memory.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/memory.rs)
- [engine/src/watchdog/circuits/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/mod.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/circuits/memory.rs, lines 8 to 11](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/memory.rs#L8-L11)

## See also

- [engine/src/watchdog/circuits/memory.rs](../source/engine-watchdog-circuits-memory.md)
