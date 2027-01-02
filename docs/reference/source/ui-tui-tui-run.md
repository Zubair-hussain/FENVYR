# Run in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

Run shows the interface until the user leaves. It returns update.ErrRestart when a new version was installed.

## Signature

```
func Run(e Engine, root string, up Updater) error
```

## Source

```
func Run(e Engine, root string, up Updater) error {
	m := New(e, root)
	m.up = up
	p := tea.NewProgram(m, tea.WithAltScreen(), tea.WithMouseCellMotion())
	m.send = func(msg tea.Msg) { p.Send(msg) }
	_, err := p.Run()
	if err == nil && m.again {
		return update.ErrRestart
	}
	return err
}
```

[ui/internal/tui/tui.go, lines 134 to 144](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L134-L144)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
