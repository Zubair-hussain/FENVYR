# sync in ui/internal/browser/tabs.go

[Documentation](../README.md) · Source reference

sync matches our tabs with the browser&#x27;s. A tab that a page opened is shown, and when the shown tab is gone its neighbour takes its place.

## Signature

```
func (b *Browser) sync() error
```

## Source

```
func (b *Browser) sync() error {
	now, err := b.pages()
	if err != nil {
		return err
	}
	at := max(slices.Index(b.order, b.active), 0)
	b.order = slices.DeleteFunc(b.order, func(id string) bool { _, ok := now[id]; return !ok })
	opened := ""
	for id := range now {
		if slices.Contains(b.order, id) {
			continue
		}
		if len(b.order) >= maxTabs {
			_ = b.ask(http.MethodGet, "close/"+id, nil)
			continue
		}
		b.order = append(b.order, id)
		opened = id
	}
	switch {
	case opened != "":
		return b.show(opened, now)
	case len(b.order) == 0:
		return b.newTab()
	case !slices.Contains(b.order, b.active):
		return b.show(b.order[min(at, len(b.order)-1)], now)
	case b.s == nil:
		return b.show(b.active, now)
	}
	return nil
}
```

[ui/internal/browser/tabs.go, lines 64 to 94](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/tabs.go#L64-L94)

## See also

- [ui/internal/browser/tabs.go](../source/ui-browser-tabs.md)
