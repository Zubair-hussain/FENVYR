# where in ui/internal/tui/render.go

[Documentation](../README.md) · Source reference

where says which computer answered.

## Signature

```
func where(model string) string
```

## Source

```
func where(model string) string {
	if strings.HasPrefix(model, "cloud/") {
		return "in the cloud"
	}
	return "on this computer"
}
```

## Called from

- [ui/internal/tui/render.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go)

[ui/internal/tui/render.go, lines 448 to 453](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go#L448-L453)

## See also

- [ui/internal/tui/render.go](../source/ui-tui-render.md)
