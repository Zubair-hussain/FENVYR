# getJSON in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

## Signature

```
func getJSON(ctx context.Context, title, url string, head map[string]string, out any) error
```

## Source

```
func getJSON(ctx context.Context, title, url string, head map[string]string, out any) error {
	res, err := fetch(ctx, title, http.MethodGet, url, head, nil)
	if err != nil {
		return err
	}
	return decode(title, res, out)
}
```

## Called from

- [ui/internal/connect/canva.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/canva.go)
- [ui/internal/connect/code.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go)
- [ui/internal/connect/figma.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/figma.go)
- [ui/internal/connect/models.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go)
- [ui/internal/connect/notion.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/notion.go)
- [ui/internal/connect/slack.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/slack.go)

[ui/internal/connect/connect.go, lines 455 to 461](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L455-L461)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
