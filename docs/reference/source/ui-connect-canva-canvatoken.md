# canvaToken in ui/internal/connect/canva.go

[Documentation](../README.md) · Source reference

canvaToken gets a new access token and puts it with the other keys.

## Signature

```
func canvaToken(ctx context.Context, k map[string]string, form url.Values) error
```

## Source

```
func canvaToken(ctx context.Context, k map[string]string, form url.Values) error {
	res, err := fetch(ctx, "Canva", http.MethodPost, canvaAPI+"/oauth/token", map[string]string{
		"Authorization": "Basic " + base64.StdEncoding.EncodeToString([]byte(k["id"]+":"+k["secret"])),
		"Content-Type":  "application/x-www-form-urlencoded"}, []byte(form.Encode()))
	if err != nil {
		return err
	}
	var t struct {
		Access  string `json:"access_token"`
		Refresh string `json:"refresh_token"`
		Expires int64  `json:"expires_in"`
	}
	if err := decode("Canva", res, &t); err != nil {
		return err
	}
	if t.Access == "" || t.Refresh == "" {
		return errors.New("Canva did not give access. Connect it again")
	}
	k["access"], k["refresh"], k["until"] = t.Access, t.Refresh, strconv.FormatInt(time.Now().Unix()+t.Expires, 10)
	return nil
}
```

## Called from

- [ui/internal/connect/canva.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/canva.go)

[ui/internal/connect/canva.go, lines 104 to 124](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/canva.go#L104-L124)

## See also

- [ui/internal/connect/canva.go](../source/ui-connect-canva.md)
