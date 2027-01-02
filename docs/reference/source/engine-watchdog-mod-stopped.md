# stopped in engine/src/watchdog/mod.rs

[Documentation](../README.md) · Source reference

Why the watchdog ended this program, if it did.

## Signature

```
pub fn stopped(&self) -> Option<&str>
```

## Source

```
    pub fn stopped(&self) -> Option<&str> { self.it.stopped.get().map(|s| s.as_str()) }
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)
- [engine/src/proc.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/mod.rs, lines 58 to 58](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs#L58-L58)

## See also

- [engine/src/watchdog/mod.rs](../source/engine-watchdog-mod.md)
