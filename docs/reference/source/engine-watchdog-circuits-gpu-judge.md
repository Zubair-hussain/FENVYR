# judge in engine/src/watchdog/circuits/gpu.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn judge(r: &Reading, l: &Limits) -> (State, String)
```

## Source

```
pub fn judge(r: &Reading, l: &Limits) -> (State, String) {
    let most = l.battery(r.on_battery).gpu;
    let Some(now) = r.gpu else { return not_measured("the load is not known here, so models get a break of a fixed length") };
    (if now > most { State::Slow } else { State::Ok }, format!("{now}% in use, models stay near {most}% on average"))
}
```

## Called from

- [engine/src/watchdog/circuits/battery.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/battery.rs)
- [engine/src/watchdog/circuits/disk.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/disk.rs)
- [engine/src/watchdog/circuits/heat.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/heat.rs)
- [engine/src/watchdog/circuits/memory.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/memory.rs)
- [engine/src/watchdog/circuits/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/mod.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/circuits/gpu.rs, lines 13 to 17](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/gpu.rs#L13-L17)

## See also

- [engine/src/watchdog/circuits/gpu.rs](../source/engine-watchdog-circuits-gpu.md)
