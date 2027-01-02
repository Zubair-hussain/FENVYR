# rest_of in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

Everything that can be read at once, without the processor and the graphics card.

## Signature

```
pub fn rest_of(gallery: &Path) -> Reading
```

## Source

```
pub fn rest_of(gallery: &Path) -> Reading {
    let (on_battery, battery) = battery();
    let place = gallery.ancestors().find(|p| p.is_dir());
    Reading { memory_free: memory_free(), cpu_heat: processor_heat(), disk_free_mb: place.and_then(disk_free_mb), battery, on_battery, ..Reading::default() }
}
```

## Called from

- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/computer.rs, lines 35 to 39](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L35-L39)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
