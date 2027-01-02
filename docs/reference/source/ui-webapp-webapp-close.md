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
	a.web.Close()
	e, _ := a.now()
	if c, ok := e.(interface{ Close() }); ok {
		c.Close()
	}
}
```

## Called from

- [ui/internal/browser/browser.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go)
- [ui/internal/browser/browser_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser_test.go)
- [ui/internal/browser/socket.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/socket.go)
- [ui/internal/browser/tabs.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/tabs.go)
- [ui/internal/connect/connect.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go)
- [ui/internal/connect/connect_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go)
- [ui/internal/connect/figma.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/figma.go)
- [ui/internal/connect/models.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go)
- [ui/internal/connect/places_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/places_test.go)
- [ui/internal/engine/engine.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine.go)
- [ui/internal/tui/picture.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/picture.go)
- [ui/internal/tui/record_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/record_test.go)
- [ui/internal/tui/tui_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go)
- [ui/internal/update/update.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go)
- [ui/internal/update/update_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)
- [ui/internal/webapp/webapp_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp_test.go)
- [ui/main.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go)

[ui/internal/webapp/webapp.go, lines 67 to 73](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go#L67-L73)

## See also

- [ui/internal/webapp/webapp.go](../source/ui-webapp-webapp.md)
