# battery in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn battery() -> (bool, Option<u32>)
```

## Source

```
    pub fn battery() -> (bool, Option<u32>) {
        let b: Vec<PathBuf> = inside("/sys/class/power_supply").filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("BAT"))).collect();
        let on = b.iter().any(|p| std::fs::read_to_string(p.join("status")).is_ok_and(|s| s.trim() == "Discharging"));
        (on, b.iter().filter_map(|p| number(p.join("capacity"))).max())
    }
```

## Called from

- [engine/src/watchdog/circuits/cpu.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/cpu.rs)
- [engine/src/watchdog/circuits/gpu.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/gpu.rs)
- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)
- [engine/src/watchdog/limits.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/limits.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/computer.rs, lines 275 to 279](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L275-L279)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
