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

[ui/internal/tui/render.go, lines 134 to 134](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go#L134-L134)

## See also

- [ui/internal/tui/render.go](../source/ui-tui-render.md)
