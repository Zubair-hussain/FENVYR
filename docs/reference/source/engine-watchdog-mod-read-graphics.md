# read_graphics in engine/src/watchdog/mod.rs

[Documentation](../README.md) · Source reference

Asks the graphics card on its own thread, because an answer takes a tenth of a second.

## Signature

```
fn read_graphics()
```

## Source

```
fn read_graphics() {
    loop {
        if DOG.working.load(Relaxed) {
            let (load, heat) = computer::graphics();
            *lock(&DOG.graphics) = Some((Instant::now(), load, heat));
        }
        sleep(Duration::from_millis(600));
    }
}
```

[engine/src/watchdog/mod.rs, lines 165 to 173](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs#L165-L173)

## See also

- [engine/src/watchdog/mod.rs](../source/engine-watchdog-mod.md)
