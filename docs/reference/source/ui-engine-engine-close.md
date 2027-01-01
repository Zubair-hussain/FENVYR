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

- [ui/internal/engine/engine.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine.go)
- [ui/internal/tui/picture.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/picture.go)
- [ui/internal/tui/record_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/record_test.go)
- [ui/internal/tui/tui_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)
- [ui/main.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go)

[ui/internal/engine/engine.go, lines 187 to 189](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine.go#L187-L189)

## See also

- [ui/internal/engine/engine.go](../source/ui-engine-engine.md)
