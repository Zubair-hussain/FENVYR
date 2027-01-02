# stop in engine/src/watchdog/mod.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn stop(w: &Watched, circuit: &'static str, value: Option<u32>, why: &str)
```

## Source

```
fn stop(w: &Watched, circuit: &'static str, value: Option<u32>, why: &str) {
    if w.stopped.set(format!("the watchdog stopped this: {why}")).is_err() { return; }
    w.program.end();
    logs::write(Entry::Stopped { work: w.kind.name(), circuit, value });
}
```

[engine/src/watchdog/mod.rs, lines 255 to 259](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs#L255-L259)

## See also

- [engine/src/watchdog/mod.rs](../source/engine-watchdog-mod.md)
