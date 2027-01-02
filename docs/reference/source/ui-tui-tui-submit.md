# submit in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

## Signature

```
func (m *Model) submit(text string) tea.Cmd
```

## Source

```
func (m *Model) submit(text string) tea.Cmd {
	m.log = append(m.log, asked.Width(max(m.w-1, 1)).Render(hang("❯ ", first(hideKey(text), 12), m.w-2)))
	defer m.layout(true)
	if !strings.HasPrefix(text, "/") {
		if pastedError.MatchString(text) {
			return m.call("explain", map[string]any{"text": text})
		}
		return m.call("talk", map[string]any{"text": text})
	}
	name, rest, _ := strings.Cut(text, " ")
	rest = strings.TrimSpace(rest)
	args := map[string]any{"text": rest}
	switch name {
	case "/quit", "/exit":
		return tea.Quit
	case "/clear":
		m.log = nil
	case "/update":
		if m.up == nil {
			return nil
		}
		m.busy, m.step, m.started = "update", "updating", time.Now()
		return tea.Batch(m.spin.Tick, func() tea.Msg {
			v, err := m.up.Install(context.Background())
			return updatedMsg{v, err}
		})
	case "/help":
		var b strings.Builder
		for _, c := range m.commands() {
			fmt.Fprintf(&b, "  %s %s\n", title.Render(fmt.Sprintf("%-10s", c.name)), fmt.Sprintf("%-28s %s", c.args, dim.Render(c.about)))
		}
		if len(m.skills) > 0 {
			fmt.Fprintf(&b, "\n  %s\n", dim.Render(fmt.Sprintf("And %d skills. Type / and a few letters, or /skills to see where they come from.", len(m.skills))))
		}
		b.WriteString(dim.Render("\n  Enter sends, Alt+Enter adds a line, Page Up scrolls, Esc stops, Ctrl+C leaves."))
		m.log = append(m.log, b.String())
	case "/model":
		m.model = rest
		if rest == "" {
			m.log = append(m.log, "The largest installed model will be used.")
		} else {
			m.log = append(m.log, "Using "+clean(rest)+" from the next question on.")
		}
	case "/fix":
		if rest == "" || rest == "all" {
			return m.call("fix", map[string]any{"all": true})
		}
		if cmd, ok := strings.CutPrefix(rest, "run "); ok {
			return m.call("fix", map[string]any{"run": strings.Trim(strings.TrimSpace(cmd), `"`)})
		}
		return m.call("fix", args)
	case "/errors", "/undo", "/image", "/edit", "/video", "/chat", "/new", "/plugins", "/plugin", "/skills", "/explain", "/search", "/find", "/symbol", "/docs", "/index", "/models", "/watchdog", "/cloud", "/trust", "/untrust":
		return m.call(name[1:], args)
	default:
		for _, c := range m.plugins {
			if c.name == name {
				return m.call("plugin_run", map[string]any{"command": name[1:], "text": rest})
			}
		}
		// Connectors that are not connected yet say how to do that.
// … 11 more lines
```

## Called from

- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)

[ui/internal/tui/tui.go, lines 534 to 604](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L534-L604)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
