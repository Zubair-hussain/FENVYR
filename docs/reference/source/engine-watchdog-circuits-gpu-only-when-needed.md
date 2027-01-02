# only_when_needed in engine/src/watchdog/circuits/gpu.rs

[Documentation](../README.md) · Source reference

For a processor whose cores are limited already: no break until one is needed.

## Signature

```
pub fn only_when_needed() -> Pace
```

## Source

```
    pub fn only_when_needed() -> Pace { Pace { rest: 0.0, load: None, usual: false } }
```

## Called from

- [engine/src/watchdog/circuits/gpu.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/gpu.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/circuits/gpu.rs, lines 26 to 26](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/gpu.rs#L26-L26)

## See also

- [engine/src/watchdog/circuits/gpu.rs](../source/engine-watchdog-circuits-gpu.md)
