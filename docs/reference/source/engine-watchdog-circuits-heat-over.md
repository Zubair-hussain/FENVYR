# over in engine/src/watchdog/circuits/heat.rs

[Documentation](../README.md) · Source reference

How many degrees the hottest part is above its limit.

## Signature

```
pub fn over(r: &Reading, l: &Limits) -> Option<u32>
```

## Source

```
pub fn over(r: &Reading, l: &Limits) -> Option<u32> {
    [r.gpu_heat.map(|t| (t, l.heat)), r.cpu_heat.map(|t| (t, l.heat + PROCESSOR))].into_iter().flatten().filter_map(|(t, most)| t.checked_sub(most)).max()
}
```

[engine/src/watchdog/circuits/heat.rs, lines 12 to 14](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/heat.rs#L12-L14)

## See also

- [engine/src/watchdog/circuits/heat.rs](../source/engine-watchdog-circuits-heat.md)
