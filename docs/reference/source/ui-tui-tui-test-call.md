# Call in ui/internal/tui/tui_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func (f *fake) Call(m string, p map[string]any, _ func(engine.Event)) (json.RawMessage, error)
```

## Source

```
func (f *fake) Call(m string, p map[string]any, _ func(engine.Event)) (json.RawMessage, error) {
	f.method, f.params = m, p
	return json.RawMessage(f.reply), f.err
}
```

[ui/internal/tui/tui_test.go, lines 31 to 34](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go#L31-L34)

## See also

- [ui/internal/tui/tui_test.go](../source/ui-tui-tui-test.md)
