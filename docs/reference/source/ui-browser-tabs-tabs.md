# tabs in ui/internal/browser/tabs.go

[Documentation](../README.md) · Source reference

tabs lists them in the order they were opened.

## Signature

```
func (b *Browser) tabs() []Tab
```

## Source

```
func (b *Browser) tabs() []Tab {
	now, err := b.pages()
	if err != nil {
		return nil
	}
	var out []Tab
	for _, id := range b.order {
		if t, ok := now[id]; ok {
			if t.URL == "about:blank" {
				t.Title, t.URL = "", ""
			}
			out = append(out, t.Tab)
		}
	}
	return out
}
```

[ui/internal/browser/tabs.go, lines 153 to 168](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/tabs.go#L153-L168)

## See also

- [ui/internal/browser/tabs.go](../source/ui-browser-tabs.md)
