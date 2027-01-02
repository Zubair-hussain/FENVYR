# TestEscapeStopsWorkAndDoesNotQuit in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestEscapeStopsWorkAndDoesNotQuit(t *testing.T)
```

## Source

```
func TestEscapeStopsWorkAndDoesNotQuit(t *testing.T) {
	f := &fake{}
	m := screen(t, f)
	m.busy = "ask"
	if _, c := m.Update(tea.KeyMsg{Type: tea.KeyEsc}); c != nil || !f.cancelled {
		t.Error("Esc should cancel the running call")
	}
}
```

[ui/internal/tui/tui_test.go, lines 125 to 132](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go#L125-L132)

## See also

- [ui/internal/tui/tui_test.go](../source/ui-tui-tui-test.md)
