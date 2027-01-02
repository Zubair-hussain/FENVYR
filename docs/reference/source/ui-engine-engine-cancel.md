# Cancel in ui/internal/engine/engine.go

[Documentation](../README.md) · Source reference

Cancel stops the running call.

## Signature

```
func (c *Client) Cancel()
```

## Source

```
func (c *Client) Cancel() { _ = c.send(map[string]any{"id": 0, "method": "cancel"}) }
```

## Called from

- [ui/internal/connect/connect.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go)
- [ui/internal/connect/connect_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go)
- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)

[ui/internal/engine/engine.go, lines 184 to 184](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine.go#L184-L184)

## See also

- [ui/internal/engine/engine.go](../source/ui-engine-engine.md)
