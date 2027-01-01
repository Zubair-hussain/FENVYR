# findTrust in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

## Signature

```
func (m *Model) findTrust() tea.Msg
```

## Source

```
func (m *Model) findTrust() tea.Msg {
	raw, _ := m.engine.Call("status", nil, nil)
	var r struct{ Trusted bool }
	_ = json.Unmarshal(raw, &r)
	return trustMsg(r.Trusted)
}
```

[ui/internal/tui/tui.go, lines 128 to 133](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L128-L133)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
