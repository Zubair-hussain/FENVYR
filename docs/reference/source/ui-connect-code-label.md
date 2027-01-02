# label in ui/internal/connect/code.go

[Documentation](../README.md) · Source reference

label puts a text from a service on one line.

## Signature

```
func label(s string) string
```

## Source

```
func label(s string) string {
	return strings.ReplaceAll(strings.Join(strings.Fields(s), " "), "`", "'")
}
```

## Called from

- [ui/internal/connect/code.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go)
- [ui/internal/connect/slack.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/slack.go)

[ui/internal/connect/code.go, lines 72 to 74](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go#L72-L74)

## See also

- [ui/internal/connect/code.go](../source/ui-connect-code.md)
