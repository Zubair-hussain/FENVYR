# Call in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

Call has the shape of the engine&#x27;s own, so both interfaces can use either.

## Signature

```
func (h *Hub) Call(method string, params map[string]any, on func(engine.Event)) (json.RawMessage, error)
```

## Source

```
func (h *Hub) Call(method string, params map[string]any, on func(engine.Event)) (json.RawMessage, error) {
	emit := func(event string, data any) {
		if b, err := json.Marshal(data); err == nil && on != nil {
			on(engine.Event{Name: event, Data: b})
		}
	}
	name := text(params, "name")
	switch method {
	case "plugin_run":
		if s := Find(text(params, "command")); s != nil {
			return h.do(func(ctx context.Context) (any, error) { return h.ask(ctx, s, text(params, "text"), emit) })
		}
	case "connect", "disconnect":
		s := Find(name)
		if s == nil {
			return nil, fmt.Errorf("there is no connector called %q", name)
		}
		return h.do(func(ctx context.Context) (any, error) {
			if method == "disconnect" {
				return map[string]any{"connectors": states()}, saveKeys(s, nil)
			}
			with := map[string]string{}
			fields, _ := params["fields"].(map[string]any)
			for _, f := range s.Fields {
				with[f.Name] = text(fields, f.Name)
			}
			err := h.Connect(ctx, s, with, func(t string) { emit("progress", t) })
			return map[string]any{"connectors": states()}, err
		})
	case "new":
		h.mu.Lock()
		h.said = map[string][]turn{}
		h.mu.Unlock()
	case "plugins", "plugin":
		raw, err := h.Engine.Call(method, params, on)
		if err != nil {
			return raw, err
		}
		var all map[string]any
		if err := json.Unmarshal(raw, &all); err != nil || all == nil {
			return raw, nil
		}
		all["connectors"] = states()
		return json.Marshal(all)
	}
	return h.Engine.Call(method, params, on)
}
```

[ui/internal/connect/connect.go, lines 197 to 243](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L197-L243)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
