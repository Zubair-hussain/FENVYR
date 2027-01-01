# View in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

## Signature

```
func (m *Model) View() string
```

## Source

```
func (m *Model) View() string {
	if !m.ready {
		return ""
	}
	return m.view.View() + "\n" + m.foot()
}
```

[ui/internal/tui/tui.go, lines 594 to 599](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L594-L599)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
