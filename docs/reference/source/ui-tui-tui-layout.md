# layout in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

## Signature

```
func (m *Model) layout(bottom bool)
```

## Source

```
func (m *Model) layout(bottom bool) {
	if !m.ready {
		return
	}
	// The input grows with what is typed, up to eight lines.
	m.input.SetHeight(min(max(strings.Count(ansi.Wrap(m.input.Value(), max(m.w-4, 1), " "), "\n")+1, 1), min(8, max(m.h/3, 1))))
	m.view.Width = m.w
	m.view.Height = max(m.h-strings.Count(m.foot(), "\n")-1, 1)
	parts := append([]string{m.welcome()}, m.log...)
	if m.stream.Len() > 0 {
		parts = append(parts, hang("● ", clean(m.stream.String()), m.w))
	}
	m.view.SetContent(ansi.Wrap(strings.Join(parts, "\n\n"), max(m.w, 1), " "))
	if bottom {
		m.view.GotoBottom()
	}
}
```

## Called from

- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)
- [ui/internal/tui/tui_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go)

[ui/internal/tui/tui.go, lines 682 to 698](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L682-L698)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
