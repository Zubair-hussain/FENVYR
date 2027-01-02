# read in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn read(&mut self) -> Option<(u32, u32)>
```

## Source

```
    pub fn read(&mut self) -> Option<(u32, u32)> {
        let (old, new) = (self.last?, times()?);
        let total = new.total.checked_sub(old.total).filter(|t| *t > 0)?;
        self.last = Some(new);
        let part = |a: u64, b: u64| (a.saturating_sub(b) * 100 / total).min(100) as u32;
        Some((part(new.busy, old.busy), part(new.ours, old.ours)))
    }
```

[engine/src/watchdog/computer.rs, lines 48 to 54](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L48-L54)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
