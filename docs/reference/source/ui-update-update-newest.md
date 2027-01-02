# newest in ui/internal/update/update.go

[Documentation](../README.md) · Source reference

newest reads the version from the address that &quot;latest&quot; leads to.

## Signature

```
func newest(ctx context.Context) (string, error)
```

## Source

```
func newest(ctx context.Context) (string, error) {
	ctx, stop := context.WithTimeout(ctx, 20*time.Second)
	defer stop()
	r, err := http.NewRequestWithContext(ctx, http.MethodHead, Releases+"/latest", nil)
	if err != nil {
		return "", err
	}
	c := http.Client{CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse }}
	res, err := c.Do(r)
	if err != nil {
		return "", err
	}
	res.Body.Close()
	_, tag, _ := strings.Cut(res.Header.Get("Location"), "/tag/v")
	if tag == "" || number.FindString(tag) != tag {
		return "", fmt.Errorf("GitHub did not name the newest version (%d)", res.StatusCode)
	}
	return tag, nil
}
```

## Called from

- [ui/internal/update/update.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go)

[ui/internal/update/update.go, lines 120 to 138](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go#L120-L138)

## See also

- [ui/internal/update/update.go](../source/ui-update-update.md)
