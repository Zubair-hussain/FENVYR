# battery in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn battery() -> (bool, Option<u32>)
```

## Source

```
    pub fn battery() -> (bool, Option<u32>) { super::mac_battery(&ask(Path::new("/usr/bin/pmset"), &["-g", "batt"]).unwrap_or_default()) }
```

## Called from

- [engine/src/watchdog/circuits/cpu.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/cpu.rs)
- [engine/src/watchdog/circuits/gpu.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/gpu.rs)
- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)
- [engine/src/watchdog/limits.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/limits.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/computer.rs, lines 295 to 295](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L295-L295)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
