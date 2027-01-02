# linked in ui/internal/connect/code.go

[Documentation](../README.md) · Source reference

linked is a link with a text that cannot end it early.

## Signature

```
func linked(s, url string) string
```

## Source

```
func linked(s, url string) string {
	return "[" + strings.NewReplacer("[", "(", "]", ")").Replace(label(s)) + "](" + strings.NewReplacer("(", "%28", ")", "%29").Replace(url) + ")"
}
```

## Called from

- [ui/internal/connect/code.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go)
- [ui/internal/connect/notion.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/notion.go)
- [ui/internal/connect/slack.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/slack.go)

[ui/internal/connect/code.go, lines 77 to 79](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go#L77-L79)

## See also

- [ui/internal/connect/code.go](../source/ui-connect-code.md)
