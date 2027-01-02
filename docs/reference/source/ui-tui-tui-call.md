# call in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

## Signature

```
func (m *Model) call(method string, params map[string]any) tea.Cmd
```

## Source

```
func (m *Model) call(method string, params map[string]any) tea.Cmd {
	m.busy, m.step, m.started, m.streamed = method, "", time.Now(), false
	m.facts = false
	m.asked, _ = params["text"].(string)
	m.asked = hideKey(m.asked)
	if s, ok := params["run"].(string); ok {
		m.asked = "until " + s + " passes"
	}
	m.stream.Reset()
	if params == nil {
		params = map[string]any{}
	}
	if m.model != "" {
		params["model"] = m.model
	}
	return tea.Batch(m.spin.Tick, func() tea.Msg {
		raw, err := m.engine.Call(method, params, func(e engine.Event) {
			if m.send != nil {
				m.send(eventMsg(e))
			}
		})
		return resultMsg{method, raw, err}
	})
}
```

[ui/internal/tui/tui.go, lines 263 to 286](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L263-L286)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
