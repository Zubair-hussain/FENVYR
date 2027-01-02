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

[ui/internal/tui/tui.go, lines 700 to 705](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L700-L705)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
