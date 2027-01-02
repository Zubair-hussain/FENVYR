# cool_enough in engine/src/watchdog/circuits/heat.rs

[Documentation](../README.md) · Source reference

Work begins again only when the computer is clearly cooler than the limit.

## Signature

```
pub fn cool_enough(r: &Reading, l: &Limits) -> bool
```

## Source

```
pub fn cool_enough(r: &Reading, l: &Limits) -> bool { over(r, &Limits { heat: l.heat - 5, ..l.clone() }).is_none() }
```

## Called from

- [engine/src/watchdog/circuits/heat.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/heat.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/circuits/heat.rs, lines 27 to 27](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/heat.rs#L27-L27)

## See also

- [engine/src/watchdog/circuits/heat.rs](../source/engine-watchdog-circuits-heat.md)
