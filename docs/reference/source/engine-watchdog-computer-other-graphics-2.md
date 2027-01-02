# other_graphics in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

Cards of AMD and some others, as Linux shows them.

## Signature

```
pub fn other_graphics() -> (Option<u32>, Option<u32>)
```

## Source

```
    pub fn other_graphics() -> (Option<u32>, Option<u32>) {
        let cards: Vec<PathBuf> = inside("/sys/class/drm").map(|p| p.join("device")).collect();
        let heat = cards.iter().flat_map(|c| inside(&c.join("hwmon").to_string_lossy()).collect::<Vec<_>>()).filter_map(|h| number(h.join("temp1_input"))).map(|t| t / 1000).max();
        (cards.iter().filter_map(|c| number(c.join("gpu_busy_percent"))).max(), heat)
    }
```

[engine/src/watchdog/computer.rs, lines 286 to 290](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L286-L290)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
