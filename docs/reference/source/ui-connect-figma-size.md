# size in ui/internal/connect/figma.go

[Documentation](../README.md) · Source reference

## Signature

```
func (n figmaNode) size() string
```

## Source

```
func (n figmaNode) size() string {
	if n.Box == nil {
		return ""
	}
	return fmt.Sprintf(", %.0f x %.0f", n.Box.Width, n.Box.Height)
}
```

[ui/internal/connect/figma.go, lines 127 to 132](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/figma.go#L127-L132)

## See also

- [ui/internal/connect/figma.go](../source/ui-connect-figma.md)
