# not_measured in engine/src/watchdog/circuits/mod.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn not_measured(why: &str) -> (State, String)
```

## Source

```
fn not_measured(why: &str) -> (State, String) { (State::NotMeasured, why.into()) }
```

## Called from

- [engine/src/watchdog/circuits/cpu.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/cpu.rs)
- [engine/src/watchdog/circuits/disk.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/disk.rs)
- [engine/src/watchdog/circuits/gpu.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/gpu.rs)
- [engine/src/watchdog/circuits/heat.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/heat.rs)
- [engine/src/watchdog/circuits/memory.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/memory.rs)

[engine/src/watchdog/circuits/mod.rs, lines 55 to 55](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/mod.rs#L55-L55)

## See also

- [engine/src/watchdog/circuits/mod.rs](../source/engine-watchdog-circuits-mod.md)
