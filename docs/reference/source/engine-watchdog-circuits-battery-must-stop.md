# must_stop in engine/src/watchdog/circuits/battery.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn must_stop(r: &Reading) -> State
```

## Source

```
pub fn must_stop(r: &Reading) -> State { if r.on_battery && r.battery.is_some_and(|b| b < LEAST) { State::Open } else { State::Ok } }
```

## Called from

- [engine/src/watchdog/circuits/battery.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/battery.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/circuits/battery.rs, lines 18 to 18](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/battery.rs#L18-L18)

## See also

- [engine/src/watchdog/circuits/battery.rs](../source/engine-watchdog-circuits-battery.md)
