# talk in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

talk returns what was said to a service before, without the oldest parts.

## Signature

```
func (h *Hub) talk(name string) []turn
```

## Source

```
func (h *Hub) talk(name string) []turn {
	h.mu.Lock()
	defer h.mu.Unlock()
	t := h.said[name]
	return slices.Clone(t[max(0, len(t)-20):])
}
```

[ui/internal/connect/connect.go, lines 353 to 358](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L353-L358)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
