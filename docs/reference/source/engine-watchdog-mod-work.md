# work in engine/src/watchdog/mod.rs

[Documentation](../README.md) · Source reference

A model stays loaded between questions. It is only slowed while it works.

## Signature

```
pub fn work(&self) -> Work
```

## Source

```
    pub fn work(&self) -> Work { Work::begin(&self.it) }
```

[engine/src/watchdog/mod.rs, lines 62 to 62](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs#L62-L62)

## See also

- [engine/src/watchdog/mod.rs](../source/engine-watchdog-mod.md)
