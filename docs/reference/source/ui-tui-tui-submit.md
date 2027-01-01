# submit in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

## Signature

```
func (m *Model) submit(text string) tea.Cmd
```

## Source

```
func (m *Model) submit(text string) tea.Cmd {
	m.log = append(m.log, asked.Width(max(m.w-1, 1)).Render(hang("❯ ", first(text, 12), m.w-2)))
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
	case "/help":
		var b strings.Builder
		for _, c := range m.commands() {
			fmt.Fprintf(&b, "  %s %s\n", title.Render(fmt.Sprintf("%-10s", c.name)), fmt.Sprintf("%-28s %s", c.args, dim.Render(c.about)))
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
	case "/errors", "/undo", "/image", "/edit", "/video", "/chat", "/new", "/plugins", "/plugin", "/explain", "/search", "/find", "/symbol", "/docs", "/index", "/models", "/trust", "/untrust":
		return m.call(name[1:], args)
	default:
		for _, c := range m.plugins {
			if c.name == name {
				return m.call("plugin_run", map[string]any{"command": name[1:], "text": rest})
			}
		}
		m.log = append(m.log, "There is no command "+clean(name)+". Type /help to see them all.")
	}
	return nil
}
```

## Called from

- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)

[ui/internal/tui/tui.go, lines 451 to 501](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L451-L501)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
