# judge in engine/src/watchdog/circuits/disk.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn judge(r: &Reading) -> (State, String)
```

## Source

```
pub fn judge(r: &Reading) -> (State, String) {
    let Some(free) = r.disk_free_mb else { return not_measured("the free space is not known here") };
    (if free < LEAST_MB { State::Open } else { State::Ok }, format!("{:.1} GB free, pictures and videos need 1 GB", free as f64 / 1024.0))
}
```

## Called from

- [engine/src/watchdog/circuits/battery.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/battery.rs)
- [engine/src/watchdog/circuits/disk.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/disk.rs)
- [engine/src/watchdog/circuits/heat.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/heat.rs)
- [engine/src/watchdog/circuits/memory.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/memory.rs)
- [engine/src/watchdog/circuits/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/mod.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/circuits/disk.rs, lines 8 to 11](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/disk.rs#L8-L11)

## See also

- [engine/src/watchdog/circuits/disk.rs](../source/engine-watchdog-circuits-disk.md)
