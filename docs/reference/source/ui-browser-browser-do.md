# Do in ui/internal/browser/browser.go

[Documentation](../README.md) · Source reference

Do carries out one action and returns how the page looks then.

## Signature

```
func (b *Browser) Do(a Action) (View, error)
```

## Source

```
func (b *Browser) Do(a Action) (View, error) {
	b.mu.Lock()
	defer b.mu.Unlock()
	var address string
	if a.Do == "open" || a.Do == "newtab" && a.URL != "" {
		var err error
		if address, err = Address(a.URL); err != nil {
			return View{}, err
		}
	}
	if err := b.start(); err != nil {
		return View{}, err
	}
	if a.Width == 0 || a.Height == 0 {
		a.Width, a.Height = b.width, b.height
	}
	var err error
	switch a.Do {
	case "newtab":
		err = b.newTab()
	case "switch":
		var now map[string]target
		if now, err = b.pages(); err == nil {
			err = b.show(a.Tab, now)
		}
	case "close":
		err = b.closeTab(a.Tab)
	}
	if err == nil {
		err = b.size(a.Width, a.Height)
	}
	if err != nil {
		return View{}, err
	}
	if a.Do == "newtab" && address != "" {
		a.Do = "open"
	}
	switch a.Do {
	case "newtab", "switch", "close":
	case "open":
		var r struct {
			Error string `json:"errorText"`
		}
		if err = b.call("Page.navigate", map[string]any{"url": address}, &r); err == nil && r.Error != "" {
			err = errors.New("that page could not be opened: " + r.Error)
		}
	case "back", "forward":
		err = b.move(a.Do == "back")
	case "reload":
		err = b.call("Page.reload", nil, nil)
	case "click":
		for _, kind := range []string{"mousePressed", "mouseReleased"} {
			if err == nil {
				err = b.call("Input.dispatchMouseEvent", map[string]any{"type": kind, "x": a.X, "y": a.Y, "button": "left", "clickCount": 1}, nil)
			}
		}
	case "scroll":
		err = b.call("Input.dispatchMouseEvent", map[string]any{"type": "mouseWheel", "x": a.X, "y": a.Y, "deltaX": a.DX, "deltaY": a.DY}, nil)
	case "type":
		err = b.call("Input.insertText", map[string]any{"text": a.Text}, nil)
// … 32 more lines
```

[ui/internal/browser/browser.go, lines 211 to 302](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go#L211-L302)

## See also

- [ui/internal/browser/browser.go](../source/ui-browser-browser.md)
