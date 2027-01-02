# drop in ui/internal/browser/tabs.go

[Documentation](../README.md) · Source reference

drop leaves the shown tab; the size has to be set again on the next one.

## Signature

```
func (b *Browser) drop()
```

## Source

```
func (b *Browser) drop() {
	if b.s != nil {
		_ = b.s.conn.Close()
	}
	b.s, b.width, b.height = nil, 0, 0
}
```

[ui/internal/browser/tabs.go, lines 171 to 176](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/tabs.go#L171-L176)

## See also

- [ui/internal/browser/tabs.go](../source/ui-browser-tabs.md)
