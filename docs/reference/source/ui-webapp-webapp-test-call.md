# Call in ui/internal/webapp/webapp_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func (f *fake) Call(m string, _ map[string]any, on func(engine.Event)) (json.RawMessage, error)
```

## Source

```
func (f *fake) Call(m string, _ map[string]any, on func(engine.Event)) (json.RawMessage, error) {
	f.called = m
	on(engine.Event{Name: "progress", Data: json.RawMessage(`"reading"`)})
	return json.RawMessage(`{"ok":true}`), nil
}
```

[ui/internal/webapp/webapp_test.go, lines 27 to 31](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp_test.go#L27-L31)

## See also

- [ui/internal/webapp/webapp_test.go](../source/ui-webapp-webapp-test.md)
