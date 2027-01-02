# text in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

## Signature

```
func text(p map[string]any, name string) string
```

## Source

```
func text(p map[string]any, name string) string {
	s, _ := p[name].(string)
	return strings.TrimSpace(s)
}
```

[ui/internal/connect/connect.go, lines 191 to 194](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L191-L194)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
