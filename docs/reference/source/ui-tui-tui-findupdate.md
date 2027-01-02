# findUpdate in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

findUpdate asks for the newest version now, and again every half hour.

## Signature

```
func (m *Model) findUpdate() tea.Msg
```

## Source

```
func (m *Model) findUpdate() tea.Msg {
	if m.up == nil {
		return nil
	}
	s, _ := m.up.Check(context.Background())
	return newerMsg(s)
}
```

## Called from

- [ui/internal/tui/tui_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go)

[ui/internal/tui/tui.go, lines 160 to 166](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L160-L166)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
