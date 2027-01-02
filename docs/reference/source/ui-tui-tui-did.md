# did in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

## Signature

```
func (m *Model) did(ok bool, name, args, text string)
```

## Source

```
func (m *Model) did(ok bool, name, args, text string) {
	dot := green.Render("● ")
	if !ok {
		dot = red.Render("● ")
	}
	head := bold.Render(name)
	if args != "" {
		head += "(" + ansi.Truncate(strings.ReplaceAll(clean(args), "\n", " "), 70, "…") + ")"
	}
	b := hang(dot, head, m.w)
	if text = strings.TrimRight(text, "\n"); text != "" {
		b += "\n" + hang(dim.Render("  ⎿  "), text, m.w)
	}
	m.log = append(m.log, b)
}
```

[ui/internal/tui/tui.go, lines 244 to 258](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L244-L258)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
