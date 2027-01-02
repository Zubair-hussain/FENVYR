# sent in engine/src/watchdog/mod.rs

[Documentation](../README.md) · Source reference

A question leaves this computer. It is written down every time, without its text.

## Signature

```
pub fn sent(model: &'static str, bytes: usize, hidden: usize)
```

## Source

```
pub fn sent(model: &'static str, bytes: usize, hidden: usize) { logs::write(Entry::Sent { model, bytes, hidden }); }
```

[engine/src/watchdog/mod.rs, lines 128 to 128](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs#L128-L128)

## See also

- [engine/src/watchdog/mod.rs](../source/engine-watchdog-mod.md)
