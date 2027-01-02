# matches in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

## Signature

```
func (m *Model) matches() []command
```

## Source

```
func (m *Model) matches() []command {
	v := m.input.Value()
	if !strings.HasPrefix(v, "/") || strings.ContainsAny(v, " \n") {
		return nil
	}
	var out []command
	for _, c := range append(m.commands(), m.skills...) {
		if c.name == v {
			// A whole name comes before longer ones that start with it.
			out = append([]command{c}, out...)
		} else if strings.HasPrefix(c.name, v) {
			out = append(out, c)
		}
	}
	return out
}
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/skill.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/skill.rs)
- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)
- [ui/internal/tui/tui_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go)

[ui/internal/tui/tui.go, lines 611 to 626](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L611-L626)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
