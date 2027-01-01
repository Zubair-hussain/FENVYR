# Run in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

Run shows the interface until the user leaves.

## Signature

```
func Run(e Engine, root string) error
```

## Source

```
func Run(e Engine, root string) error {
	m := New(e, root)
	p := tea.NewProgram(m, tea.WithAltScreen(), tea.WithMouseCellMotion())
	m.send = func(msg tea.Msg) { p.Send(msg) }
	_, err := p.Run()
	return err
}
```

[ui/internal/tui/tui.go, lines 114 to 120](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L114-L120)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
