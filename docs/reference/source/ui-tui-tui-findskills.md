# findSkills in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

## Signature

```
func (m *Model) findSkills() tea.Msg
```

## Source

```
func (m *Model) findSkills() tea.Msg {
	raw, err := m.engine.Call("skills", map[string]any{"all": true}, nil)
	var r struct{ Skills []skillInfo }
	if err != nil || json.Unmarshal(raw, &r) != nil {
		return nil
	}
	out := skillsMsg{}
	for _, s := range r.Skills {
		out = append(out, command{"/" + clean(s.Call), "what you want", clean(s.About)})
	}
	return out
}
```

## Called from

- [ui/internal/tui/tui_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go)

[ui/internal/tui/tui.go, lines 192 to 203](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L192-L203)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
