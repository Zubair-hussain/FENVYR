# Wrap in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

Wrap puts the connectors in front of an engine.

## Signature

```
func Wrap(e Engine, root string, open func(url string)) *Hub
```

## Source

```
func Wrap(e Engine, root string, open func(url string)) *Hub {
	return &Hub{Engine: e, root: root, open: open, said: map[string][]turn{}}
}
```

[ui/internal/connect/connect.go, lines 145 to 147](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L145-L147)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
