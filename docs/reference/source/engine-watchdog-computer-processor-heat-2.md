# processor_heat in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn processor_heat() -> Option<u32>
```

## Source

```
    pub fn processor_heat() -> Option<u32> {
        inside("/sys/class/thermal").filter(|p| std::fs::read_to_string(p.join("type")).is_ok_and(|t| t.contains("pkg_temp") || t.contains("cpu"))).filter_map(|p| number(p.join("temp"))).map(|t| t / 1000).max()
    }
```

## Called from

- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)

[engine/src/watchdog/computer.rs, lines 281 to 283](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L281-L283)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
