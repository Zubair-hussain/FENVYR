# notionPage in ui/internal/connect/notion.go

[Documentation](../README.md) · Source reference

notionPage finds the page in a link. The ID stands at the end of the path, or in p when the page is open on top of another.

## Signature

```
func notionPage(text string) (string, bool)
```

## Source

```
func notionPage(text string) (string, bool) {
	u, err := url.Parse(text)
	if err != nil {
		return "", false
	}
	if p := notionID.FindString(u.Query().Get("p")); p != "" {
		return p, true
	}
	p := notionID.FindString(strings.TrimRight(u.Path, "/"))
	return p, p != ""
}
```

## Called from

- [ui/internal/connect/notion.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/notion.go)

[ui/internal/connect/notion.go, lines 36 to 46](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/notion.go#L36-L46)

## See also

- [ui/internal/connect/notion.go](../source/ui-connect-notion.md)
