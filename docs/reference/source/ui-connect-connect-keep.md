# keep in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

keep downloads a picture or film into the gallery.

## Signature

```
func keep(ctx context.Context, title, url, name string) (string, string, error)
```

## Source

```
func keep(ctx context.Context, title, url, name string) (string, string, error) {
	if !strings.HasPrefix(url, "https://") && !strings.HasPrefix(url, testing_) {
		return "", "", fmt.Errorf("%s gave an address that is not safe to open", title)
	}
	res, err := fetch(ctx, title, http.MethodGet, url, nil, nil)
	if err != nil {
		return "", "", err
	}
	defer res.Body.Close()
	const most = 500 << 20
	b, err := io.ReadAll(io.LimitReader(res.Body, most+1))
	if err != nil || len(b) > most {
		return "", "", fmt.Errorf("the file from %s could not be downloaded", title)
	}
	ext := map[string]string{"image/png": ".png", "image/jpeg": ".jpg", "video/mp4": ".mp4"}[http.DetectContentType(b)]
	if ext == "" {
		return "", "", fmt.Errorf("%s did not send a picture or a video", title)
	}
	file := name + "-" + time.Now().Format("20060102-150405") + ext
	if err := os.MkdirAll(home.Gallery(), 0o755); err != nil {
		return "", "", err
	}
	path := filepath.Join(home.Gallery(), file)
	return file, path, os.WriteFile(path, b, 0o644)
}
```

[ui/internal/connect/connect.go, lines 472 to 496](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L472-L496)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
