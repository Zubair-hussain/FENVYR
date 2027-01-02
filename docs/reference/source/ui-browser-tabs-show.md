# show in ui/internal/browser/tabs.go

[Documentation](../README.md) · Source reference

show connects to a tab and brings it to the front.

## Signature

```
func (b *Browser) show(id string, now map[string]target) error
```

## Source

```
func (b *Browser) show(id string, now map[string]target) error {
	t, ok := now[id]
	if !ok || !slices.Contains(b.order, id) {
		return errors.New("that tab is closed")
	}
	if id == b.active && b.s != nil {
		return nil
	}
	s, err := dial(t.Socket)
	if err != nil {
		return err
	}
	b.drop()
	b.s, b.active = s, id
	return b.ask(http.MethodGet, "activate/"+id, nil)
}
```

[ui/internal/browser/tabs.go, lines 97 to 112](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/tabs.go#L97-L112)

## See also

- [ui/internal/browser/tabs.go](../source/ui-browser-tabs.md)
