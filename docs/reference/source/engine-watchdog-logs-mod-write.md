# write in engine/src/watchdog/logs/mod.rs

[Documentation](../README.md) · Source reference

A log that cannot be written must not stop the work. Tests leave your log alone.

## Signature

```
pub fn write(e: Entry)
```

## Source

```
pub fn write(e: Entry) { if !cfg!(test) { let _ = write_to(&folder(), e, MOST); } }
```

## Called from

- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)
- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)
- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
- [engine/src/plugin.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/plugin.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [engine/src/skill.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/skill.rs)
- [engine/src/watchdog/limits.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/limits.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)
- [ui/internal/browser/browser.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go)
- [ui/internal/browser/socket.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/socket.go)
- [ui/internal/webapp/store.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/store.go)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)

[engine/src/watchdog/logs/mod.rs, lines 39 to 39](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/logs/mod.rs#L39-L39)

## See also

- [engine/src/watchdog/logs/mod.rs](../source/engine-watchdog-logs-mod.md)
