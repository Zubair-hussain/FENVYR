# canvaHead in ui/internal/connect/canva.go

[Documentation](../README.md) · Source reference

canvaHead renews the access in time. A refresh token works only once, so the new one is saved before anything else happens.

## Signature

```
func canvaHead(ctx context.Context) (map[string]string, error)
```

## Source

```
func canvaHead(ctx context.Context) (map[string]string, error) {
	canvaMu.Lock()
	defer canvaMu.Unlock()
	k := keys(canva)
	if k == nil {
		return nil, errors.New("Canva is not connected any more")
	}
	if until, _ := strconv.ParseInt(k["until"], 10, 64); time.Now().Unix() > until-120 {
		if err := canvaToken(ctx, k, url.Values{"grant_type": {"refresh_token"}, "refresh_token": {k["refresh"]}}); err != nil {
			return nil, err
		}
		if err := saveKeys(canva, k); err != nil {
			return nil, err
		}
	}
	return bearer(k["access"]), nil
}
```

## Called from

- [ui/internal/connect/canva.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/canva.go)

[ui/internal/connect/canva.go, lines 130 to 146](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/canva.go#L130-L146)

## See also

- [ui/internal/connect/canva.go](../source/ui-connect-canva.md)
