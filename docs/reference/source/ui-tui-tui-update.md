# Update in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

## Signature

```
func (m *Model) Update(msg tea.Msg) (tea.Model, tea.Cmd)
```

## Source

```
func (m *Model) Update(msg tea.Msg) (tea.Model, tea.Cmd) {
	switch msg := msg.(type) {
	case tea.WindowSizeMsg:
		m.w, m.h = msg.Width, msg.Height
		if !m.ready {
			m.view = viewport.New(m.w, 1)
			m.ready = true
		}
		m.input.SetWidth(max(m.w-1, 10))
		m.layout(true)
		return m, nil
	case spinner.TickMsg:
		if m.busy == "" {
			return m, nil
		}
		var c tea.Cmd
		m.spin, c = m.spin.Update(msg)
		return m, c
	case eventMsg:
		e := engine.Event(msg)
		switch e.Name {
		case "progress":
			m.step = clean(e.Text())
		case "facts":
			if s := render("facts", e.Data, false); s != "" {
				m.did(true, "Look up", m.asked, s)
			}
			m.facts = true
			m.layout(true)
		case "token":
			if m.facts && !m.streamed {
				m.log = append(m.log, dim.Render("  What the model thinks. It can be wrong."))
			}
			m.streamed = true
			m.stream.WriteString(e.Text())
			m.layout(m.view.AtBottom())
		}
		return m, nil
	case trustMsg:
		m.trusted = bool(msg)
		return m, nil
	case pluginsMsg:
		m.plugins = msg
		return m, nil
	case resultMsg:
		stick := m.view.AtBottom()
		if m.stream.Len() > 0 {
			m.say(clean(m.stream.String()))
			m.stream.Reset()
		}
		switch {
		case msg.err != nil && msg.err.Error() == "stopped":
			m.log = append(m.log, hang(dim.Render("  ⎿  "), red.Render("Stopped. What should I do instead?"), m.w))
		case msg.err != nil:
			name := names[msg.method]
			if name == "" {
				name = "Answer"
			}
			m.did(false, name, m.asked, red.Render("Error: "+clean(msg.err.Error())))
		default:
// … 77 more lines
```

## Called from

- [ui/internal/tui/record_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/record_test.go)
- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)
- [ui/internal/tui/tui_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go)

[ui/internal/tui/tui.go, lines 232 to 368](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L232-L368)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
