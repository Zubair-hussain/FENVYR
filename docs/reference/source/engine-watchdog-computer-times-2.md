# times in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn times() -> Option<Times>
```

## Source

```
    pub fn times() -> Option<Times> {
        let t = std::fs::read_to_string("/proc/stat").ok()?;
        let n: Vec<u64> = t.lines().next()?.split_whitespace().skip(1).take(8).filter_map(|x| x.parse().ok()).collect();
        let total: u64 = n.iter().sum();
        Some(Times { busy: total - n.get(3)? - n.get(4)?, total, ours: 0 })
    }
```

## Called from

- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)

[engine/src/watchdog/computer.rs, lines 234 to 239](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L234-L239)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
