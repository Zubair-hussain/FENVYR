# Call in ui/internal/connect/connect_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func (f *fake) Call(string, map[string]any, func(engine.Event)) (json.RawMessage, error)
```

## Source

```
func (f *fake) Call(string, map[string]any, func(engine.Event)) (json.RawMessage, error) {
	f.called++
	return json.RawMessage(`{"plugins":[]}`), nil
}
```

[ui/internal/connect/connect_test.go, lines 26 to 29](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go#L26-L29)

## See also

- [ui/internal/connect/connect_test.go](../source/ui-connect-connect-test.md)
