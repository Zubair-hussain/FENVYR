# TestEveryLineFitsTheWindow in ui/internal/tui/tui_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func TestEveryLineFitsTheWindow(t *testing.T)
```

## Source

```
func TestEveryLineFitsTheWindow(t *testing.T) {
	for _, size := range [][2]int{{80, 24}, {40, 12}, {120, 40}} {
		f := &fake{reply: `{"hits":[{"file":"` + strings.Repeat("long/", 40) + `a.go","line":3,"text":"` + strings.Repeat("word ", 60) + `"}]}`}
		m := screen(t, f)
		m.Update(tea.WindowSizeMsg{Width: size[0], Height: size[1]})
		enter(m, "/search x")
		m.input.SetValue("/")
		m.layout(true)
		lines := strings.Split(m.View(), "\n")
		if len(lines) > size[1] {
			t.Errorf("%v: %d lines", size, len(lines))
		}
		for _, l := range lines {
			if w := ansi.StringWidth(l); w > size[0] {
				t.Errorf("%v: line is %d wide: %q", size, w, ansi.Strip(l))
			}
		}
	}
}
```

[ui/internal/tui/tui_test.go, lines 105 to 123](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go#L105-L123)

## See also

- [ui/internal/tui/tui_test.go](../source/ui-tui-tui-test.md)
