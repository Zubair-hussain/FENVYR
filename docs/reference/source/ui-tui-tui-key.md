# key in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

## Signature

```
func (m *Model) key(k tea.KeyMsg) (tea.Cmd, bool)
```

## Source

```
func (m *Model) key(k tea.KeyMsg) (tea.Cmd, bool) {
	menu := m.matches()
	switch k.String() {
	case "ctrl+c", "esc":
		if m.busy != "" {
			m.engine.Cancel()
			m.step = "stopping"
			return nil, true
		}
		if k.String() == "ctrl+c" {
			return tea.Quit, true
		}
		m.input.Reset()
		m.layout(false)
		return nil, true
	case "pgup", "pgdown", "ctrl+home", "ctrl+end":
		switch k.String() {
		case "pgup":
			m.view.PageUp()
		case "pgdown":
			m.view.PageDown()
		case "ctrl+home":
			m.view.GotoTop()
		default:
			m.view.GotoBottom()
		}
		return nil, true
	case "up", "down":
		d := map[string]int{"up": -1, "down": 1}[k.String()]
		if len(menu) > 0 {
			m.pick = (m.pick + d + len(menu)) % len(menu)
			return nil, true
		}
		if len(m.history) > 0 && !strings.Contains(m.input.Value(), "\n") {
			m.hpos = min(max(m.hpos+d, 0), len(m.history))
			if m.hpos == len(m.history) {
				m.input.Reset()
			} else {
				m.input.SetValue(m.history[m.hpos])
			}
			return nil, true
		}
	case "tab":
		if len(menu) > 0 {
			m.input.SetValue(menu[m.pick].name + " ")
			m.input.CursorEnd()
			m.layout(false)
		}
		return nil, true
	case "?":
		if m.input.Value() == "" && m.busy == "" {
			return m.submit("/help"), true
		}
	case "enter":
		// Text pasted with line breaks arrives as one paste, not as Enter.
		if k.Paste {
			return nil, false
		}
		text := strings.TrimSpace(m.input.Value())
		if len(menu) > 0 && text != menu[m.pick].name {
// … 18 more lines
```

[ui/internal/tui/tui.go, lines 448 to 525](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L448-L525)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
