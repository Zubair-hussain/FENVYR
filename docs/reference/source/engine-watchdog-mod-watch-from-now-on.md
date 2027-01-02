# watch_from_now_on in engine/src/watchdog/mod.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn watch_from_now_on()
```

## Source

```
fn watch_from_now_on() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let t = std::thread::spawn(watch);
        let _ = THREAD.set(t.thread().clone());
        std::thread::spawn(read_graphics);
    });
}
```

## Called from

- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/mod.rs, lines 104 to 111](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs#L104-L111)

## See also

- [engine/src/watchdog/mod.rs](../source/engine-watchdog-mod.md)
