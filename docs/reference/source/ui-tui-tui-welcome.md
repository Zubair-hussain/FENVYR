# welcome in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

welcome is the box at the top: who this is, where it works, and what to try.

## Signature

```
func (m *Model) welcome() string
```

## Source

```
func (m *Model) welcome() string {
	fox := title.Render("█▄     ▄█\n█████████\n██▄███▄██\n ▀▀█▄█▀▀ ")
	about := m.about
	if about == "" {
		about = "reading the project"
	}
	w := min(m.w-2, 104)
	left := lipgloss.JoinVertical(lipgloss.Center, "", bold.Render("Welcome to Fenvyr"), "", fox, "",
		ansi.Truncate(clean(m.root), max(min(w-42, 44)-2, 24), "…"), dim.Render(about), "")
	tips := []string{
		title.Render("Try this"),
		"/fix " + dim.Render("repairs the errors in this project"),
		"/image " + dim.Render("a red fox in the snow, 4k"),
		"/video " + dim.Render("30s the fox finds its way home"),
		"/sightaud " + dim.Render("looks for security problems"),
		"",
		title.Render("Private"),
		dim.Render("Only connectors you add go online."),
	}
	body := left
	if w >= 76 {
		side := min(w-42, 44)
		line := dim.Render(strings.TrimSuffix(strings.Repeat("│\n", 9), "\n"))
		body = lipgloss.JoinHorizontal(lipgloss.Center, lipgloss.PlaceHorizontal(side, lipgloss.Center, left), line, "  ", strings.Join(tips, "\n"))
	}
	return lipgloss.NewStyle().Border(lipgloss.RoundedBorder()).BorderForeground(accent).Width(max(w, 1)).MaxWidth(max(m.w, 1)).Render(body)
}
```

## Called from

- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)
- [ui/internal/tui/tui_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go)

[ui/internal/tui/tui.go, lines 206 to 232](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L206-L232)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
