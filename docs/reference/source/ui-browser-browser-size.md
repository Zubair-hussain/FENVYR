# size in ui/internal/browser/browser.go

[Documentation](../README.md) · Source reference

## Signature

```
func (b *Browser) size(w, h int) error
```

## Source

```
func (b *Browser) size(w, h int) error {
	if w == 0 || h == 0 {
		if b.width != 0 {
			return nil
		}
		w, h = 1024, 720
	}
	w, h = min(max(w, 320), 1920), min(max(h, 240), 2000)
	if w == b.width && h == b.height {
		return nil
	}
	err := b.call("Emulation.setDeviceMetricsOverride", map[string]any{"width": w, "height": h, "deviceScaleFactor": 1, "mobile": false}, nil)
	if err == nil {
		b.width, b.height = w, h
	}
	return err
}
```

[ui/internal/browser/browser.go, lines 304 to 320](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go#L304-L320)

## See also

- [ui/internal/browser/browser.go](../source/ui-browser-browser.md)
