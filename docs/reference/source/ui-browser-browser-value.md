# value in ui/internal/browser/browser.go

[Documentation](../README.md) · Source reference

## Signature

```
func (b *Browser) value(script string) string
```

## Source

```
func (b *Browser) value(script string) string {
	var r struct {
		Result struct {
			Value string `json:"value"`
		} `json:"result"`
	}
	_ = b.call("Runtime.evaluate", map[string]any{"expression": script, "returnByValue": true}, &r)
	return r.Result.Value
}
```

## Called from

- [ui/internal/browser/browser.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go)

[ui/internal/browser/browser.go, lines 198 to 206](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go#L198-L206)

## See also

- [ui/internal/browser/browser.go](../source/ui-browser-browser.md)
