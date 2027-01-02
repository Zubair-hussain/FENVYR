# card_stopped in engine/src/create.rs

[Documentation](../README.md) · Source reference

The driver was reset, or the card ran out of memory. Another try can work.

## Signature

```
fn card_stopped(why: &str) -> bool
```

## Source

```
fn card_stopped(why: &str) -> bool {
    ["DeviceLost", "device lost", "deadlock would occur", "OutOfDeviceMemory", "graph execution failed", "compute failed", "failed to allocate"].iter().any(|w| why.contains(w))
}
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)

[engine/src/create.rs, lines 203 to 205](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs#L203-L205)

## See also

- [engine/src/create.rs](../source/engine-create.md)
