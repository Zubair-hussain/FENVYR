# note in engine/src/watchdog/mod.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn note(w: &Watched, r: &Reading)
```

## Source

```
fn note(w: &Watched, r: &Reading) {
    let mut s = lock(&w.seen);
    s.cpu = s.cpu.max(r.cpu);
    s.gpu = s.gpu.max(r.gpu);
    s.heat = s.heat.max(heat::hottest(r));
    if let Some(g) = r.gpu { s.gpu_sum += g as u64; s.gpu_count += 1; }
}
```

[engine/src/watchdog/mod.rs, lines 247 to 253](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs#L247-L253)

## See also

- [engine/src/watchdog/mod.rs](../source/engine-watchdog-mod.md)
