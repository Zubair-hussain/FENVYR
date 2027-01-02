# begin in engine/src/watchdog/mod.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn begin(w: &Arc<Watched>) -> Work
```

## Source

```
    fn begin(w: &Arc<Watched>) -> Work {
        { let mut s = lock(&w.seen); s.users += 1; if s.users == 1 { *s = Seen { users: 1, since: Some(Instant::now()), ..Seen::default() }; } }
        if let Some(t) = THREAD.get() { t.unpark(); }
        Work(w.clone())
    }
```

## Called from

- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/mod.rs, lines 68 to 72](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs#L68-L72)

## See also

- [engine/src/watchdog/mod.rs](../source/engine-watchdog-mod.md)
