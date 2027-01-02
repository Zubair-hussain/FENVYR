# severity in ui/internal/tui/render.go

[Documentation](../README.md) · Source reference

## Signature

```
func severity(s string) string
```

## Source

```
func severity(s string) string {
	switch s {
	case "critical", "high", "error":
		return red.Bold(true).Render(s)
	case "medium", "warning":
		return yellow.Render(s)
	}
	return dim.Render(s)
}
```

## Called from

- [ui/internal/tui/render.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go)

[ui/internal/tui/render.go, lines 136 to 144](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go#L136-L144)

## See also

- [ui/internal/tui/render.go](../source/ui-tui-render.md)
