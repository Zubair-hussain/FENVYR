# write in ui/internal/webapp/store.go

[Documentation](../README.md) · Source reference

## Signature

```
func write(path string, v any) error
```

## Source

```
func write(path string, v any) error { return home.Write(path, v) }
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

[ui/internal/webapp/store.go, lines 44 to 44](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/store.go#L44-L44)

## See also

- [ui/internal/webapp/store.go](../source/ui-webapp-store.md)
