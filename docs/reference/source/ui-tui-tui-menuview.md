# menuView in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

## Signature

```
func (m *Model) menuView() string
```

## Source

```
func (m *Model) menuView() string {
	ms := m.matches()
	if len(ms) == 0 {
		return ""
	}
	m.pick = min(m.pick, len(ms)-1)
	// Leave room for the header, one line of text, the input and the status.
	show := max(1, min(8, m.h-m.input.Height()-5))
	from := max(0, min(m.pick-show/2, len(ms)-show))
	var b strings.Builder
	for i, c := range ms[from:min(from+show, len(ms))] {
		line := fmt.Sprintf("  %-14s %s", c.name, c.about)
		if from+i == m.pick {
			line = title.Render(line)
		} else {
			line = dim.Render(line)
		}
		b.WriteString(ansi.Truncate(line, m.w, "…") + "\n")
	}
	return b.String()
}
```

## Called from

- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)

[ui/internal/tui/tui.go, lines 628 to 648](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L628-L648)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
