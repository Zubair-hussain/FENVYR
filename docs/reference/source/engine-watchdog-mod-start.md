# start in engine/src/watchdog/mod.rs

[Documentation](../README.md) · Source reference

Limits this program, and begins to watch. Called once, before any work.

## Signature

```
pub fn start()
```

## Source

```
pub fn start() {
    let l = limits().battery(computer::battery().0);
    if !computer::behave(l.cpu) { logs::write(Entry::NoProcessorLimit); }
    DOG.cap.store(l.cpu, Relaxed);
    watch_from_now_on();
}
```

## Called from

- [engine/src/audit.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs)
- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)
- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
- [engine/src/main.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/main.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [engine/src/watchdog/limits.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/limits.rs)
- [ui/internal/browser/browser.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)
- [ui/main.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go)

[engine/src/watchdog/mod.rs, lines 97 to 102](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs#L97-L102)

## See also

- [engine/src/watchdog/mod.rs](../source/engine-watchdog-mod.md)
