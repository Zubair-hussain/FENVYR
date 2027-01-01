# enter in ui/internal/tui/tui_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func enter(m *Model, text string)
```

## Source

```
func enter(m *Model, text string) {
	m.input.SetValue(text)
	_, c := m.Update(tea.KeyMsg{Type: tea.KeyEnter})
	run(m, c)
}
```

## Called from

- [ui/internal/tui/tui_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go)

[ui/internal/tui/tui_test.go, lines 42 to 46](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go#L42-L46)

## See also

- [ui/internal/tui/tui_test.go](../source/ui-tui-tui-test.md)
