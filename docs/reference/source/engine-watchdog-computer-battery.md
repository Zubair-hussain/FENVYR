# battery in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn battery() -> (bool, Option<u32>)
```

## Source

```
    pub fn battery() -> (bool, Option<u32>) {
        let mut s: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
        if unsafe { GetSystemPowerStatus(&mut s) } == 0 { return (false, None); }
        (s.ACLineStatus == 0, (s.BatteryLifePercent <= 100).then_some(s.BatteryLifePercent as u32))
    }
```

## Called from

- [engine/src/watchdog/circuits/cpu.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/cpu.rs)
- [engine/src/watchdog/circuits/gpu.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/gpu.rs)
- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)
- [engine/src/watchdog/limits.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/limits.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/computer.rs, lines 167 to 171](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L167-L171)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
