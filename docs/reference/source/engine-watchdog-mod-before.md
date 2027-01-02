# before in engine/src/watchdog/mod.rs

[Documentation](../README.md) · Source reference

Before heavy work: refuses it when it would do harm, and waits while the computer is hot.

## Signature

```
pub fn before(kind: Kind, cancel: &AtomicBool, progress: &dyn Fn(&str)) -> Result<()>
```

## Source

```
pub fn before(kind: Kind, cancel: &AtomicBool, progress: &dyn Fn(&str)) -> Result<()> {
    let start = Instant::now();
    let mut first_heat = None;
    loop {
        let mut r = computer::rest_of(&gallery());
        if kind != Kind::Tool { (r.gpu, r.gpu_heat) = computer::graphics(); }
        if let Some((circuit, value, why)) = refuse(kind, &r) {
            logs::write(Entry::Refused { work: kind.name(), circuit, value });
            bail!("the watchdog did not start this: {why}");
        }
        let l = limits();
        // Only a computer that is really hot has to wait. Then it waits until it is cool.
        let wait = if first_heat.is_none() { heat::over(&r, &l).is_some() } else { !heat::cool_enough(&r, &l) };
        if kind == Kind::Tool || !wait {
            if first_heat.is_some() { logs::write(Entry::Cooled { seconds: start.elapsed().as_secs(), heat: first_heat }); }
            return Ok(());
        }
        if first_heat.is_none() { first_heat = heat::hottest(&r); progress("letting the computer cool down first"); }
        if start.elapsed() > Duration::from_secs(300) {
            logs::write(Entry::Refused { work: kind.name(), circuit: heat::NAME, value: heat::hottest(&r) });
            bail!("the watchdog did not start this: the computer is still hot after 5 minutes. Close other programs, and check that air can reach the fan");
        }
        for _ in 0..10 { if cancel.load(Relaxed) { bail!("stopped"); } sleep(Duration::from_millis(200)); }
    }
}
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)

[engine/src/watchdog/mod.rs, lines 131 to 155](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs#L131-L155)

## See also

- [engine/src/watchdog/mod.rs](../source/engine-watchdog-mod.md)
