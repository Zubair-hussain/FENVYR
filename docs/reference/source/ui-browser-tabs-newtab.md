# newTab in ui/internal/browser/tabs.go

[Documentation](../README.md) · Source reference

## Signature

```
func (b *Browser) newTab() error
```

## Source

```
func (b *Browser) newTab() error {
	if len(b.order) >= maxTabs {
		return errors.New("close a tab first: 20 are open")
	}
	var t target
	if err := b.ask(http.MethodPut, "new?about:blank", &t); err != nil {
		return err
	}
	b.order = append(b.order, t.ID)
	return b.show(t.ID, map[string]target{t.ID: t})
}
```

## Called from

- [ui/internal/browser/browser.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go)
- [ui/internal/browser/tabs.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/tabs.go)

[ui/internal/browser/tabs.go, lines 114 to 124](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/tabs.go#L114-L124)

## See also

- [ui/internal/browser/tabs.go](../source/ui-browser-tabs.md)
