# ask in ui/internal/browser/tabs.go

[Documentation](../README.md) · Source reference

ask uses the browser&#x27;s own list of tabs.

## Signature

```
func (b *Browser) ask(method, path string, out any) error
```

## Source

```
func (b *Browser) ask(method, path string, out any) error {
	req, err := http.NewRequest(method, "http://127.0.0.1:"+b.port+"/json/"+path, nil)
	if err != nil {
		return err
	}
	res, err := (&http.Client{Timeout: 5 * time.Second}).Do(req)
	if err != nil {
		return err
	}
	defer res.Body.Close()
	if res.StatusCode != http.StatusOK {
		return errors.New("the browser refused: " + res.Status)
	}
	if out == nil {
		return nil
	}
	return json.NewDecoder(io.LimitReader(res.Body, 4<<20)).Decode(out)
}
```

[ui/internal/browser/tabs.go, lines 29 to 46](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/tabs.go#L29-L46)

## See also

- [ui/internal/browser/tabs.go](../source/ui-browser-tabs.md)
