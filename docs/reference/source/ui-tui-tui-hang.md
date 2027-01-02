# hang in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

hang writes text after a mark and keeps later lines aligned with the first.

## Signature

```
func hang(mark, text string, width int) string
```

## Source

```
func hang(mark, text string, width int) string {
	in := lipgloss.Width(mark)
	lines := strings.Split(ansi.Wrap(text, max(width-in-1, 8), " "), "\n")
	return mark + strings.Join(lines, "\n"+strings.Repeat(" ", in))
}
```

[ui/internal/tui/tui.go, lines 235 to 239](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L235-L239)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
