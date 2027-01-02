# move in ui/internal/browser/browser.go

[Documentation](../README.md) · Source reference

## Signature

```
func (b *Browser) move(back bool) error
```

## Source

```
func (b *Browser) move(back bool) error {
	var h struct {
		Current int `json:"currentIndex"`
		Entries []struct {
			ID  int    `json:"id"`
			URL string `json:"url"`
		} `json:"entries"`
	}
	if err := b.call("Page.getNavigationHistory", nil, &h); err != nil {
		return err
	}
	to := h.Current + 1
	if back {
		to = h.Current - 1
	}
	if to < 0 || to >= len(h.Entries) || h.Entries[to].URL == "about:blank" {
		return nil
	}
	return b.call("Page.navigateToHistoryEntry", map[string]any{"entryId": h.Entries[to].ID}, nil)
}
```

[ui/internal/browser/browser.go, lines 322 to 341](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go#L322-L341)

## See also

- [ui/internal/browser/browser.go](../source/ui-browser-browser.md)
