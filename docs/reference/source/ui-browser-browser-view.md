# view in ui/internal/browser/browser.go

[Documentation](../README.md) · Source reference

## Signature

```
func (b *Browser) view(read bool) (View, error)
```

## Source

```
func (b *Browser) view(read bool) (View, error) {
	v := View{Width: b.width, Height: b.height, URL: b.value("location.href"), Title: b.value("document.title"), Tabs: b.tabs(), Active: b.active}
	if read {
		v.Text = b.value("(document.body ? document.body.innerText : '').slice(0, 20000)")
	}
	var shot struct {
		Data []byte `json:"data"`
	}
	// A page that is changing may refuse once, so a picture is asked for again.
	var err error
	for range 3 {
		if b.s == nil {
			return v, errors.New("the browser stopped. Try again")
		}
		if err = b.call("Page.captureScreenshot", map[string]any{"format": "jpeg", "quality": 70}, &shot); err == nil {
			break
		}
		time.Sleep(200 * time.Millisecond)
	}
	v.Image = shot.Data
	return v, err
}
```

[ui/internal/browser/browser.go, lines 343 to 364](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go#L343-L364)

## See also

- [ui/internal/browser/browser.go](../source/ui-browser-browser.md)
