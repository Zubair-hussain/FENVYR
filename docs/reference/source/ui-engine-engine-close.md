# Close in ui/internal/engine/engine.go

[Documentation](../README.md) · Source reference

Close ends the engine and, with it, the model server.

## Signature

```
func (c *Client) Close()
```

## Source

```
func (c *Client) Close() {
	_ = c.in.Close()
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

[ui/internal/engine/engine.go, lines 187 to 189](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine.go#L187-L189)

## See also

- [ui/internal/engine/engine.go](../source/ui-engine-engine.md)
