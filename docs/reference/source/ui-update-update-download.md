# download in ui/internal/update/update.go

[Documentation](../README.md) · Source reference

## Signature

```
func download(ctx context.Context, url string, most int64) ([]byte, error)
```

## Source

```
func download(ctx context.Context, url string, most int64) ([]byte, error) {
	r, err := http.NewRequestWithContext(ctx, http.MethodGet, url, nil)
	if err != nil {
		return nil, err
	}
	res, err := http.DefaultClient.Do(r)
	if err != nil {
		return nil, fmt.Errorf("the download failed: %w", err)
	}
	defer res.Body.Close()
	if res.StatusCode != http.StatusOK {
		return nil, fmt.Errorf("the download failed: %s (%d)", url, res.StatusCode)
	}
	b, err := io.ReadAll(io.LimitReader(res.Body, most+1))
	if err == nil && int64(len(b)) > most {
		err = errors.New("it is too large")
	}
	if err != nil {
		return nil, fmt.Errorf("the download failed: %w", err)
	}
	return b, nil
}
```

## Called from

- [ui/internal/update/update.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go)

[ui/internal/update/update.go, lines 245 to 266](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go#L245-L266)

## See also

- [ui/internal/update/update.go](../source/ui-update-update.md)
