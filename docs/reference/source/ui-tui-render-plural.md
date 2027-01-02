# plural in ui/internal/tui/render.go

[Documentation](../README.md) · Source reference

## Signature

```
func plural(n, word string) string
```

## Source

```
func plural(n, word string) string {
	if n != "1" {
		word += "s"
	}
	return n + " " + word
}
```

## Called from

- [ui/internal/tui/render.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go)
- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)

[ui/internal/tui/render.go, lines 196 to 201](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go#L196-L201)

## See also

- [ui/internal/tui/render.go](../source/ui-tui-render.md)
