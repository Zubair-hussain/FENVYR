# indent in ui/internal/tui/render.go

[Documentation](../README.md) · Source reference

## Signature

```
func indent(s string) string
```

## Source

```
func indent(s string) string { return "    " + strings.ReplaceAll(s, "\n", "\n    ") }
```

## Called from

- [ui/internal/tui/render.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go)
- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)

[ui/internal/tui/render.go, lines 154 to 154](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go#L154-L154)

## See also

- [ui/internal/tui/render.go](../source/ui-tui-render.md)
