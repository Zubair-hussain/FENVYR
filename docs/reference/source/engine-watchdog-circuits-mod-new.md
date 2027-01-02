# new in engine/src/watchdog/circuits/mod.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn new(needs: u32) -> Breaker
```

## Source

```
    pub fn new(needs: u32) -> Breaker { Breaker { needs, bad: 0 } }
```

[engine/src/watchdog/circuits/mod.rs, lines 42 to 42](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/mod.rs#L42-L42)

## See also

- [engine/src/watchdog/circuits/mod.rs](../source/engine-watchdog-circuits-mod.md)
