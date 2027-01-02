# pages in ui/internal/browser/tabs.go

[Documentation](../README.md) · Source reference

## Signature

```
func (b *Browser) pages() (map[string]target, error)
```

## Source

```
func (b *Browser) pages() (map[string]target, error) {
	var all []target
	if err := b.ask(http.MethodGet, "list", &all); err != nil {
		return nil, err
	}
	out := map[string]target{}
	for _, t := range all {
		if t.Type == "page" {
			out[t.ID] = t
		}
	}
	return out, nil
}
```

## Called from

- [ui/internal/browser/browser.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go)
- [ui/internal/browser/tabs.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/tabs.go)

[ui/internal/browser/tabs.go, lines 48 to 60](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/tabs.go#L48-L60)

## See also

- [ui/internal/browser/tabs.go](../source/ui-browser-tabs.md)
