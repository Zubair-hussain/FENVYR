# all in engine/src/watchdog/circuits/mod.rs

[Documentation](../README.md) · Source reference

Every circuit that depends on a measurement, for `fenvyr watchdog`.

## Signature

```
pub fn all(r: &Reading, l: &Limits) -> Vec<Circuit>
```

## Source

```
pub fn all(r: &Reading, l: &Limits) -> Vec<Circuit> {
    let c = |name, (state, says): (State, String)| Circuit { name, state, says };
    vec![c(cpu::NAME, cpu::judge(r, l)), c(gpu::NAME, gpu::judge(r, l)), c(heat::NAME, heat::judge(r, l)), c(memory::NAME, memory::judge(r)), c(disk::NAME, disk::judge(r)), c(battery::NAME, battery::judge(r))]
}
```

[engine/src/watchdog/circuits/mod.rs, lines 50 to 53](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/circuits/mod.rs#L50-L53)

## See also

- [engine/src/watchdog/circuits/mod.rs](../source/engine-watchdog-circuits-mod.md)
