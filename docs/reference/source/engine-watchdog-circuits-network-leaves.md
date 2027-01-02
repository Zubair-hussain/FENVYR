# leaves in engine/src/watchdog/circuits/network.rs

[Documentation](../README.md) · Source reference

True when a program talks to another computer, or lets other computers call it.

## Signature

```
pub fn leaves(all: &[Connection]) -> bool
```

## Source

```
pub fn leaves(all: &[Connection]) -> bool { all.iter().any(|(here, there)| !local(there.as_ref().unwrap_or(here))) }
```

## Called from

- [engine/src/watchdog/circuits/network.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/network.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/circuits/network.rs, lines 17 to 17](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/network.rs#L17-L17)

## See also

- [engine/src/watchdog/circuits/network.rs](../source/engine-watchdog-circuits-network.md)
