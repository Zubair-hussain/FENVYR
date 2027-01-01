# Init in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

## Signature

```
func (m *Model) Init() tea.Cmd
```

## Source

```
func (m *Model) Init() tea.Cmd {
	return tea.Batch(textarea.Blink, m.call("index", nil), m.findPlugins, m.findTrust)
}
```

[ui/internal/tui/tui.go, lines 122 to 124](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L122-L124)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
