# join in ui/internal/connect/connect_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func join(h *Hub, name string, fields map[string]any) error
```

## Source

```
func join(h *Hub, name string, fields map[string]any) error {
	_, err := h.Call("connect", map[string]any{"name": name, "fields": fields}, nil)
	return err
}
```

[ui/internal/connect/connect_test.go, lines 93 to 96](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go#L93-L96)

## See also

- [ui/internal/connect/connect_test.go](../source/ui-connect-connect-test.md)
