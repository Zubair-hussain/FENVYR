# foot in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

foot is the part below the conversation: the work line, the input between two lines, and the command menu or the status under it.

## Signature

```
func (m *Model) foot() string
```

## Source

```
func (m *Model) foot() string {
	rule := dim.Render(strings.Repeat("─", max(m.w, 1)))
	work := ""
	if m.busy != "" {
		s := m.step
		if s == "" {
			s = "thinking"
		}
		if r := []rune(s); unicode.IsLetter(r[0]) {
			r[0] = unicode.ToUpper(r[0])
			s = string(r)
		}
		work = m.spin.View() + " " + title.Render(s+"…") + dim.Render(fmt.Sprintf(" (%ds · esc to interrupt)", int(time.Since(m.started).Seconds())))
	}
	under := m.menuView()
	if under == "" {
		builds := "builds: ask first"
		if m.trusted {
			builds = "builds: allowed"
		}
		model := m.model
		if model == "" {
			model = "auto model"
		}
		l, r := "  ? for shortcuts", builds+" · "+clean(model)+"  "
		under = ansi.Truncate(dim.Render(l+strings.Repeat(" ", max(m.w-lipgloss.Width(l)-lipgloss.Width(r), 2))+r), m.w, "…")
	}
	return ansi.Truncate(work, m.w, "…") + "\n" + rule + "\n" + m.input.View() + "\n" + rule + "\n" + strings.TrimRight(under, "\n")
}
```

[ui/internal/tui/tui.go, lines 652 to 680](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L652-L680)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
