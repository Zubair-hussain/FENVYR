# fetch in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

fetch sends one request and returns the open answer. Anything but a good answer becomes an error in plain words.

## Signature

```
func fetch(ctx context.Context, title, method, url string, head map[string]string, body []byte) (*http.Response, error)
```

## Source

```
func fetch(ctx context.Context, title, method, url string, head map[string]string, body []byte) (*http.Response, error) {
	r, err := http.NewRequestWithContext(ctx, method, url, bytes.NewReader(body))
	if err != nil {
		return nil, err
	}
	for k, v := range head {
		r.Header.Set(k, v)
	}
	res, err := client.Do(r)
	if err != nil {
		return nil, unreachable(title, err)
	}
	if res.StatusCode/100 == 2 {
		return res, nil
	}
	defer res.Body.Close()
	b, _ := io.ReadAll(io.LimitReader(res.Body, 64<<10))
	return nil, refused(title, res.StatusCode, reason(b))
}
```

## Called from

- [ui/internal/connect/canva.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/canva.go)
- [ui/internal/connect/connect.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go)
- [ui/internal/connect/figma.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/figma.go)
- [ui/internal/connect/models.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go)
- [ui/internal/connect/notion.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/notion.go)
- [ui/internal/connect/places_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/places_test.go)

[ui/internal/connect/connect.go, lines 381 to 399](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L381-L399)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
