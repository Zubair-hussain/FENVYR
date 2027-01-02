# drop in engine/src/watchdog/mod.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn drop(&mut self)
```

## Source

```
    fn drop(&mut self) {
        let mut s = lock(&self.0.seen);
        s.users -= 1;
        let took = s.since.map_or(Duration::ZERO, |t| t.elapsed());
        if s.users == 0 && took > Duration::from_secs(2) {
            logs::write(Entry::Done { work: self.0.kind.name(), seconds: took.as_secs(), cpu_top: s.cpu, gpu_top: s.gpu, gpu_average: s.gpu_sum.checked_div(s.gpu_count).map(|a| a as u32), heat_top: s.heat, rested_percent: (s.rested.as_secs_f32() / took.as_secs_f32() * 100.0) as u32 });
        }
    }
```

[engine/src/watchdog/mod.rs, lines 75 to 82](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs#L75-L82)

## See also

- [engine/src/watchdog/mod.rs](../source/engine-watchdog-mod.md)
