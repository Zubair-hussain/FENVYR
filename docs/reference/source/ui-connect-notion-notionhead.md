# notionHead in ui/internal/connect/notion.go

[Documentation](../README.md) · Source reference

## Signature

```
func notionHead(key string) map[string]string
```

## Source

```
func notionHead(key string) map[string]string {
	h := bearer(key)
	h["Notion-Version"], h["Content-Type"] = "2026-12-01", "application/json"
	return h
}
```

## Called from

- [ui/internal/connect/notion.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/notion.go)

[ui/internal/connect/notion.go, lines 26 to 30](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/notion.go#L26-L30)

## See also

- [ui/internal/connect/notion.go](../source/ui-connect-notion.md)
