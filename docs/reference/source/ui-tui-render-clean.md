# clean in ui/internal/tui/render.go

[Documentation](../README.md) · Source reference

clean removes control codes, so text from a project file cannot recolour, move or retitle the user&#x27;s terminal.

## Signature

```
func clean(s string) string
```

## Source

```
func clean(s string) string {
	return control.ReplaceAllString(strings.ReplaceAll(s, "\t", "    "), "")
}
```

## Called from

- [ui/internal/tui/render.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go)
- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)
- [ui/internal/tui/tui_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go)

[ui/internal/tui/render.go, lines 32 to 34](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go#L32-L34)

## See also

- [ui/internal/tui/render.go](../source/ui-tui-render.md)
