# Close in ui/internal/webapp/webapp.go

[Documentation](../README.md) · Source reference

Close ends the engine that is running.

## Signature

```
func (a *App) Close()
```

## Source

```
func (a *App) Close() {
	e, _ := a.now()
	if c, ok := e.(interface{ Close() }); ok {
		c.Close()
	}
}
```

## Called from

- [ui/internal/engine/engine.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine.go)
- [ui/internal/tui/picture.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/picture.go)
- [ui/internal/tui/record_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/record_test.go)
- [ui/internal/tui/tui_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)
- [ui/main.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go)

[ui/internal/webapp/webapp.go, lines 55 to 60](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go#L55-L60)

## See also

- [ui/internal/webapp/webapp.go](../source/ui-webapp-webapp.md)
