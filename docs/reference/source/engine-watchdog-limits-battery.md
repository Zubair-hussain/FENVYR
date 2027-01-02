# battery in engine/src/watchdog/limits.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn battery(&self, on_battery: bool) -> Limits
```

## Source

```
    pub fn battery(&self, on_battery: bool) -> Limits {
        let most = if on_battery { ON_BATTERY } else { 100 };
        Limits { cpu: self.cpu.min(most), gpu: self.gpu.min(most), ..self.clone() }
    }
```

## Called from

- [engine/src/watchdog/circuits/cpu.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/cpu.rs)
- [engine/src/watchdog/circuits/gpu.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/gpu.rs)
- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)
- [engine/src/watchdog/limits.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/limits.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/limits.rs, lines 40 to 43](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/limits.rs#L40-L43)

## See also

- [engine/src/watchdog/limits.rs](../source/engine-watchdog-limits.md)
