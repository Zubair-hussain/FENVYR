# run in ui/internal/tui/tui_test.go

[Documentation](../README.md) · Source reference

run carries out commands the way Bubble Tea would, without the spinner.

## Signature

```
func run(m *Model, c tea.Cmd)
```

## Source

```
func run(m *Model, c tea.Cmd) {
	if c == nil {
		return
	}
	switch msg := c().(type) {
	case tea.BatchMsg:
		for _, c := range msg {
			run(m, c)
		}
	case resultMsg:
		m.Update(msg)
	}
}
```

[ui/internal/tui/tui_test.go, lines 51 to 63](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go#L51-L63)

## See also

- [ui/internal/tui/tui_test.go](../source/ui-tui-tui-test.md)
