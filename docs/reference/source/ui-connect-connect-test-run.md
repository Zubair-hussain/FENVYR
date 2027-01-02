# run in ui/internal/connect/connect_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func run(h *Hub, command, text string) (result, string, error)
```

## Source

```
func run(h *Hub, command, text string) (result, string, error) {
	var r result
	var streamed string
	raw, err := h.Call("plugin_run", map[string]any{"command": command, "text": text}, func(e engine.Event) {
		if e.Name == "token" {
			var s string
			_ = json.Unmarshal(e.Data, &s)
			streamed += s
		}
	})
	_ = json.Unmarshal(raw, &r)
	return r, streamed, err
}
```

[ui/internal/connect/connect_test.go, lines 79 to 91](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go#L79-L91)

## See also

- [ui/internal/connect/connect_test.go](../source/ui-connect-connect-test.md)
