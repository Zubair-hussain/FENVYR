# cut in ui/internal/connect/code.go

[Documentation](../README.md) · Source reference

cut shortens a text without breaking a letter.

## Signature

```
func cut(s string, most int) string
```

## Source

```
func cut(s string, most int) string {
	if s = strings.TrimSpace(s); len(s) <= most {
		return s
	}
	return strings.ToValidUTF8(s[:most], "") + "\n\n(cut here, it is longer)"
}
```

[ui/internal/connect/code.go, lines 64 to 69](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go#L64-L69)

## See also

- [ui/internal/connect/code.go](../source/ui-connect-code.md)
