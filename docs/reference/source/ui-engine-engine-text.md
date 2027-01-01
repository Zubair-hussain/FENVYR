# Text in ui/internal/engine/engine.go

[Documentation](../README.md) · Source reference

Text returns the event&#x27;s data when it is a plain string.

## Signature

```
func (e Event) Text() string
```

## Source

```
func (e Event) Text() string {
	var s string
	_ = json.Unmarshal(e.Data, &s)
	return s
}
```

[ui/internal/engine/engine.go, lines 24 to 28](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine.go#L24-L28)

## See also

- [ui/internal/engine/engine.go](../source/ui-engine-engine.md)
