# hottest in engine/src/watchdog/circuits/heat.rs

[Documentation](../README.md) · Source reference

The value to show and to log: the hottest part.

## Signature

```
pub fn hottest(r: &Reading) -> Option<u32>
```

## Source

```
pub fn hottest(r: &Reading) -> Option<u32> { r.gpu_heat.max(r.cpu_heat) }
```

## Called from

- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/circuits/heat.rs, lines 17 to 17](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/heat.rs#L17-L17)

## See also

- [engine/src/watchdog/circuits/heat.rs](../source/engine-watchdog-circuits-heat.md)
