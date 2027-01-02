# Cancel in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

Cancel stops the running call, here or in the engine.

## Signature

```
func (h *Hub) Cancel()
```

## Source

```
func (h *Hub) Cancel() {
	h.mu.Lock()
	stop := h.cancel
	h.mu.Unlock()
	if stop != nil {
		stop()
	} else if h.Engine != nil {
		h.Engine.Cancel()
	}
}
```

## Called from

- [ui/internal/connect/connect.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go)
- [ui/internal/connect/connect_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go)
- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)

[ui/internal/connect/connect.go, lines 158 to 167](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L158-L167)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
