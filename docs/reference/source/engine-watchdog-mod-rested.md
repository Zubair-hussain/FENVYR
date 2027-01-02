# rested in engine/src/watchdog/mod.rs

[Documentation](../README.md) · Source reference

Breaks do not count towards a time limit.

## Signature

```
pub fn rested(&self) -> Duration
```

## Source

```
    pub fn rested(&self) -> Duration { Duration::from_millis(self.it.rested_ms.load(Relaxed)) }
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)
- [engine/src/proc.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs)

[engine/src/watchdog/mod.rs, lines 60 to 60](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs#L60-L60)

## See also

- [engine/src/watchdog/mod.rs](../source/engine-watchdog-mod.md)
