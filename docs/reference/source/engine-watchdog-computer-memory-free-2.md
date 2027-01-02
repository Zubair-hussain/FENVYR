# memory_free in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn memory_free() -> Option<u32>
```

## Source

```
    pub fn memory_free() -> Option<u32> {
        let t = std::fs::read_to_string("/proc/meminfo").ok()?;
        let get = |k: &str| t.lines().find_map(|l| l.strip_prefix(k)?.split_whitespace().next()?.parse::<u64>().ok());
        Some((get("MemAvailable:")? * 100 / get("MemTotal:").filter(|t| *t > 0)?) as u32)
    }
```

## Called from

- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)

[engine/src/watchdog/computer.rs, lines 269 to 273](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L269-L273)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
