# works in engine/src/watchdog/mod.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn works(&self) -> bool
```

## Source

```
    fn works(&self) -> bool { lock(&self.seen).users > 0 }
```

## Called from

- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/mod.rs, lines 51 to 51](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs#L51-L51)

## See also

- [engine/src/watchdog/mod.rs](../source/engine-watchdog-mod.md)
