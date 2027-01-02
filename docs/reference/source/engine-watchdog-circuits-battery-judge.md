# judge in engine/src/watchdog/circuits/battery.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn judge(r: &Reading) -> (State, String)
```

## Source

```
pub fn judge(r: &Reading) -> (State, String) {
    if !r.on_battery { return (State::Ok, "on mains power".into()); }
    let Some(left) = r.battery else { return (State::Slow, format!("on battery, nothing goes above {ON_BATTERY}%")) };
    (if left < NO_DRAWING { State::Open } else { State::Slow }, format!("{left}% left without the charger, nothing goes above {ON_BATTERY}%, no drawing below {NO_DRAWING}%"))
}
```

## Called from

- [engine/src/watchdog/circuits/battery.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/battery.rs)
- [engine/src/watchdog/circuits/disk.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/disk.rs)
- [engine/src/watchdog/circuits/heat.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/heat.rs)
- [engine/src/watchdog/circuits/memory.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/memory.rs)
- [engine/src/watchdog/circuits/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/mod.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/circuits/battery.rs, lines 12 to 16](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/battery.rs#L12-L16)

## See also

- [engine/src/watchdog/circuits/battery.rs](../source/engine-watchdog-circuits-battery.md)
