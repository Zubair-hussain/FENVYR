# limits in engine/src/watchdog/mod.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn limits() -> Limits
```

## Source

```
fn limits() -> Limits { lock(&DOG.limits).clone() }
```

## Called from

- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/mod.rs, lines 94 to 94](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs#L94-L94)

## See also

- [engine/src/watchdog/mod.rs](../source/engine-watchdog-mod.md)
