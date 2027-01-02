# new in engine/src/watchdog/circuits/gpu.rs

[Documentation](../README.md) · Source reference

For the graphics card. A model that writes uses all of it, so the usual break comes at once: a card at full speed for the allowed time is at its limit.

## Signature

```
pub fn new(limit: u32) -> Pace
```

## Source

```
    pub fn new(limit: u32) -> Pace { Pace { rest: 1.0 - limit as f32 / 100.0, load: None, usual: true } }
```

[engine/src/watchdog/circuits/gpu.rs, lines 24 to 24](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/gpu.rs#L24-L24)

## See also

- [engine/src/watchdog/circuits/gpu.rs](../source/engine-watchdog-circuits-gpu.md)
