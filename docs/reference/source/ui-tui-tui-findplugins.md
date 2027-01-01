# findPlugins in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

## Signature

```
func (m *Model) findPlugins() tea.Msg
```

## Source

```
func (m *Model) findPlugins() tea.Msg {
	raw, err := m.engine.Call("plugins", nil, nil)
	var r struct{ Plugins []pluginInfo }
	if err != nil || json.Unmarshal(raw, &r) != nil {
		return nil
	}
	out := pluginsMsg{}
	for _, p := range r.Plugins {
		if p.On {
			out = append(out, command{"/" + clean(p.Command), clean(p.Args), clean(p.About)})
		}
	}
	return out
}
```

## Called from

- [ui/internal/tui/tui_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go)

[ui/internal/tui/tui.go, lines 135 to 148](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L135-L148)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
