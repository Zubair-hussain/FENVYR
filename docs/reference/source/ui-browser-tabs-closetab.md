# closeTab in ui/internal/browser/tabs.go

[Documentation](../README.md) · Source reference

## Signature

```
func (b *Browser) closeTab(id string) error
```

## Source

```
func (b *Browser) closeTab(id string) error {
	if !slices.Contains(b.order, id) {
		return nil
	}
	// The browser ends with its last tab, so a blank one is opened first.
	if len(b.order) == 1 {
		if err := b.newTab(); err != nil {
			return err
		}
	}
	at := slices.Index(b.order, id)
	if err := b.ask(http.MethodGet, "close/"+id, nil); err != nil {
		return err
	}
	b.order = slices.Delete(b.order, at, at+1)
	if id != b.active {
		return nil
	}
	b.drop()
	now, err := b.pages()
	if err != nil {
		return err
	}
	return b.show(b.order[min(at, len(b.order)-1)], now)
}
```

## Called from

- [ui/internal/browser/browser.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go)

[ui/internal/browser/tabs.go, lines 126 to 150](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/tabs.go#L126-L150)

## See also

- [ui/internal/browser/tabs.go](../source/ui-browser-tabs.md)
