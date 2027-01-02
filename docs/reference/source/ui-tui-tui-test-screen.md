# screen in ui/internal/tui/tui_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func screen(t *testing.T, f *fake) *Model
```

## Source

```
func screen(t *testing.T, f *fake) *Model {
	t.Helper()
	m := New(f, "C:/work/shop")
	m.Update(tea.WindowSizeMsg{Width: 80, Height: 24})
	return m
}
```

## Called from

- [ui/internal/tui/tui_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go)

[ui/internal/tui/tui_test.go, lines 37 to 42](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go#L37-L42)

## See also

- [ui/internal/tui/tui_test.go](../source/ui-tui-tui-test.md)
