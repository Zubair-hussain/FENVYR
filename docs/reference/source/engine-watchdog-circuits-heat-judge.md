# judge in engine/src/watchdog/circuits/heat.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn judge(r: &Reading, l: &Limits) -> (State, String)
```

## Source

```
pub fn judge(r: &Reading, l: &Limits) -> (State, String) {
    let parts: Vec<String> = [("graphics card", r.gpu_heat), ("processor", r.cpu_heat)].iter().filter_map(|(n, t)| t.map(|t| format!("{n} {t} °C"))).collect();
    if parts.is_empty() { return not_measured("the temperature is not known here"); }
    let state = match over(r, l) { None => State::Ok, Some(d) if d < TOO_HOT => State::Slow, Some(_) => State::Open };
    (state, format!("{}, slower from {} °C, stopped at {} °C", parts.join(", "), l.heat, l.heat + TOO_HOT))
}
```

## Called from

- [engine/src/watchdog/circuits/battery.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/battery.rs)
- [engine/src/watchdog/circuits/disk.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/disk.rs)
- [engine/src/watchdog/circuits/heat.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/heat.rs)
- [engine/src/watchdog/circuits/memory.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/memory.rs)
- [engine/src/watchdog/circuits/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/mod.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/circuits/heat.rs, lines 19 to 24](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/heat.rs#L19-L24)

## See also

- [engine/src/watchdog/circuits/heat.rs](../source/engine-watchdog-circuits-heat.md)
