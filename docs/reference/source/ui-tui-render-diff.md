# diff in ui/internal/tui/render.go

[Documentation](../README.md) · Source reference

diff numbers the lines of a change and colours the ones that differ.

## Signature

```
func diff(d string, width int) (text string, plus, minus int)
```

## Source

```
func diff(d string, width int) (text string, plus, minus int) {
	var b strings.Builder
	was, now, seen := 0, 0, false
	for l := range strings.SplitSeq(strings.TrimRight(clean(d), "\n"), "\n") {
		if h := hunk.FindStringSubmatch(l); h != nil {
			was, _ = strconv.Atoi(h[1])
			now, _ = strconv.Atoi(h[2])
			if seen {
				b.WriteString(dim.Render("     ...") + "\n")
			}
			seen = true
			continue
		}
		if !seen || strings.HasPrefix(l, "\\") {
			continue
		}
		mark, code := " ", l
		if l != "" {
			mark, code = l[:1], l[1:]
		}
		n, style := now, lipgloss.NewStyle()
		switch mark {
		case "+":
			style, now, plus = added, now+1, plus+1
		case "-":
			n, style, was, minus = was, removed, was+1, minus+1
		default:
			was, now = was+1, now+1
		}
		row := ansi.Truncate(fmt.Sprintf("%5d %s %s", n, mark, code), width, "…")
		b.WriteString(style.Render(row+strings.Repeat(" ", max(width-lipgloss.Width(row), 0))) + "\n")
	}
	return strings.TrimRight(b.String(), "\n"), plus, minus
}
```

[ui/internal/tui/render.go, lines 159 to 192](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go#L159-L192)

## See also

- [ui/internal/tui/render.go](../source/ui-tui-render.md)
