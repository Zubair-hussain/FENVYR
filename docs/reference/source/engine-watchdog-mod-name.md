# name in engine/src/watchdog/mod.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn name(self) -> &'static str
```

## Source

```
    fn name(self) -> &'static str { match self { Kind::Tool => "tool", Kind::Model => "model", Kind::Draw => "drawing" } }
```

[engine/src/watchdog/mod.rs, lines 41 to 41](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs#L41-L41)

## See also

- [engine/src/watchdog/mod.rs](../source/engine-watchdog-mod.md)
