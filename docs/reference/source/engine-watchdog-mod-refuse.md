# refuse in engine/src/watchdog/mod.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn refuse(kind: Kind, r: &Reading) -> Option<(&'static str, Option<u32>, &'static str)>
```

## Source

```
fn refuse(kind: Kind, r: &Reading) -> Option<(&'static str, Option<u32>, &'static str)> {
    if kind != Kind::Model && disk::judge(r).0 == State::Open { return Some((disk::NAME, r.disk_free_mb.map(|m| m as u32), "less than 1 GB is free on the disk. Delete something first")); }
    if kind != Kind::Tool && memory::judge(r).0 == State::Open { return Some((memory::NAME, r.memory_free, "the memory is almost full. Close other programs and try again")); }
    if kind == Kind::Draw && battery::judge(r).0 == State::Open { return Some((battery::NAME, r.battery, "the battery is almost empty. Connect the charger and try again")); }
    None
}
```

## Called from

- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)
- [ui/internal/connect/connect_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go)
- [ui/internal/connect/places_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/places_test.go)

[engine/src/watchdog/mod.rs, lines 157 to 162](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs#L157-L162)

## See also

- [engine/src/watchdog/mod.rs](../source/engine-watchdog-mod.md)
