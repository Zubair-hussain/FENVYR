# remember in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

## Signature

```
func (h *Hub) remember(name, question, answer string)
```

## Source

```
func (h *Hub) remember(name, question, answer string) {
	h.mu.Lock()
	defer h.mu.Unlock()
	h.said[name] = append(h.said[name], turn{true, question}, turn{false, answer})
}
```

## Called from

- [ui/internal/connect/models.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)

[ui/internal/connect/connect.go, lines 360 to 364](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L360-L364)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
