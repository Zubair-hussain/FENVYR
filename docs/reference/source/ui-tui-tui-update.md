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
	case lookMsg:
		return m, m.findUpdate
	case newerMsg:
		s := update.State(msg)
		if s.Newer && s.Latest != m.newer.Latest {
			m.log = append(m.log, title.Render("Fenvyr "+s.Latest+" is ready. Type /update to install it."))
			m.layout(m.view.AtBottom())
		}
		m.newer = s
		return m, tea.Tick(30*time.Minute, func(time.Time) tea.Msg { return lookMsg{} })
	case updatedMsg:
		m.busy = ""
		if msg.err != nil {
			m.did(false, "Update", "", red.Render(clean(msg.err.Error())))
			m.layout(true)
			return m, nil
		}
		m.again = true
		return m, tea.Quit
// … 99 more lines
```

## Called from

- [ui/internal/tui/record_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/record_test.go)
- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)
- [ui/internal/tui/tui_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go)

[ui/internal/tui/tui.go, lines 288 to 446](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L288-L446)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
