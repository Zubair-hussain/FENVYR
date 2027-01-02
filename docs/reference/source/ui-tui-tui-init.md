# Init in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

## Signature

```
func (m *Model) Init() tea.Cmd
```

## Source

```
func (m *Model) Init() tea.Cmd {
	return tea.Batch(textarea.Blink, m.call("index", nil), m.findPlugins, m.findSkills, m.findTrust, m.findUpdate)
}
```

[ui/internal/tui/tui.go, lines 146 to 148](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L146-L148)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
