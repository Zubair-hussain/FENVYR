# judge in engine/src/watchdog/circuits/cpu.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn judge(r: &Reading, l: &Limits) -> (State, String)
```

## Source

```
pub fn judge(r: &Reading, l: &Limits) -> (State, String) {
    let most = l.battery(r.on_battery).cpu;
    let Some(now) = r.cpu else { return not_measured("the load is not known here") };
    (if now > most { State::Slow } else { State::Ok }, format!("{now}% in use, Fenvyr stays below {most}%"))
}
```

## Called from

- [engine/src/watchdog/circuits/battery.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/battery.rs)
- [engine/src/watchdog/circuits/disk.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/disk.rs)
- [engine/src/watchdog/circuits/heat.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/heat.rs)
- [engine/src/watchdog/circuits/memory.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/memory.rs)
- [engine/src/watchdog/circuits/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/mod.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/circuits/cpu.rs, lines 10 to 14](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/cpu.rs#L10-L14)

## See also

- [engine/src/watchdog/circuits/cpu.rs](../source/engine-watchdog-circuits-cpu.md)
