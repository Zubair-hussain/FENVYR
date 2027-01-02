# decode in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

## Signature

```
func decode(title string, res *http.Response, out any) error
```

## Source

```
func decode(title string, res *http.Response, out any) error {
	defer res.Body.Close()
	if err := json.NewDecoder(io.LimitReader(res.Body, 80<<20)).Decode(out); err != nil {
		return fmt.Errorf("%s sent something that cannot be read: %w", title, err)
	}
	return nil
}
```

## Called from

- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
- [ui/internal/connect/canva.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/canva.go)
- [ui/internal/connect/connect.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go)
- [ui/internal/connect/notion.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/notion.go)

[ui/internal/connect/connect.go, lines 463 to 469](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L463-L469)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
