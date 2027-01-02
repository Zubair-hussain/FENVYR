// Package tui is the terminal interface.
package tui

import (
	"context"
	"encoding/json"
	"fmt"
	"regexp"
	"strings"
	"time"
	"unicode"

	"github.com/charmbracelet/bubbles/spinner"
	"github.com/charmbracelet/bubbles/textarea"
	"github.com/charmbracelet/bubbles/viewport"
	tea "github.com/charmbracelet/bubbletea"
	"github.com/charmbracelet/lipgloss"
	"github.com/charmbracelet/x/ansi"

	"github.com/Zubair-hussain/fenvyr/ui/internal/connect"
	"github.com/Zubair-hussain/fenvyr/ui/internal/engine"
	"github.com/Zubair-hussain/fenvyr/ui/internal/update"
)

// Engine is the part of the engine client this package needs.
type Engine interface {
	Call(method string, params map[string]any, onEvent func(engine.Event)) (json.RawMessage, error)
	Cancel()
}

// Updater looks for a new version and installs it.
type Updater interface {
	Check(context.Context) (update.State, error)
	Install(context.Context) (string, error)
}

type command struct{ name, args, about string }

var commands = []command{
	{"/errors", "[file]", "find errors in the project"},
	{"/fix", "[file:line] or run CMD", "fix errors, or fix until a command passes"},
	{"/undo", "", "take back the newest fix"},
	{"/image", "what to draw", "draw a picture (add 4k for a large one)"},
	{"/edit", "[picture] what to change", "change a picture, or the newest one"},
	{"/video", "topic", "a short film (say how long: 30s)"},
	{"/chat", "anything", "talk about anything"},
	{"/new", "", "forget the conversation so far"},
	{"/explain", "file:line or an error", "explain code or a pasted error"},
	{"/search", "words", "ranked search"},
	{"/find", "text", "exact text search"},
	{"/symbol", "name", "where something is defined"},
	{"/docs", "topic", "offline documentation"},
	{"/index", "", "read the project again"},
	{"/plugins", "", "installed plugins"},
	{"/plugin", "add FOLDER, remove, on, off", "manage plugins"},
	{"/skills", "[words]", "skills written for Claude Code and Codex: list or search"},
	{"/models", "", "installed models"},
	{"/model", "name", "choose the model"},
	{"/cloud", "[connect ADDRESS KEY, off]", "stronger models with a paid key"},
	{"/watchdog", "[cpu, gpu or heat N]", "how busy and hot this computer is, and the limits"},
	{"/trust", "", "allow full compiler checks here"},
	{"/untrust", "", "stop allowing them"},
	{"/update", "", "install the newest version"},
	{"/clear", "", "clear the screen"},
	{"/help", "", "show this list"},
	{"/quit", "", "leave"},
}

type (
	eventMsg engine.Event
	// pluginsMsg holds the commands that plugins add.
	pluginsMsg []command
	// skillsMsg holds the commands that call skills.
	skillsMsg []command
	resultMsg struct {
		method string
		raw    json.RawMessage
		err    error
	}
)

// Model is the whole screen.
type Model struct {
	engine   Engine
	send     func(tea.Msg)
	view     viewport.Model
	input    textarea.Model
	spin     spinner.Model
	log      []string
	stream   strings.Builder
	about    string
	trusted  bool
	asked    string
	streamed bool
	facts    bool
	busy     string
	step     string
	started  time.Time
	root     string
	model    string
	pick     int
	history  []string
	hpos     int
	w, h     int
	ready    bool
	plugins  []command
	skills   []command
	up       Updater
	newer    update.State
	again    bool
}

func New(e Engine, root string) *Model {
	in := textarea.New()
	in.Placeholder = "Ask anything, or describe a picture or a video"
	in.ShowLineNumbers = false
	in.SetPromptFunc(2, func(line int) string {
		if line == 0 {
			return "❯ "
		}
		return "  "
	})
	in.CharLimit = 0
	in.SetHeight(1)
	in.FocusedStyle.CursorLine = lipgloss.NewStyle()
	in.FocusedStyle.Prompt = lipgloss.NewStyle().Foreground(accent)
	in.KeyMap.InsertNewline.SetKeys("alt+enter", "ctrl+j")
	in.Focus()
	return &Model{engine: e, root: root, input: in, spin: spinner.New(spinner.WithSpinner(spinner.Spinner{Frames: []string{"·", "◇", "◈", "◆", "◈", "◇"}, FPS: time.Second / 7}), spinner.WithStyle(lipgloss.NewStyle().Foreground(accent)))}
}

// Run shows the interface until the user leaves.
// It returns update.ErrRestart when a new version was installed.
func Run(e Engine, root string, up Updater) error {
	m := New(e, root)
	m.up = up
	p := tea.NewProgram(m, tea.WithAltScreen(), tea.WithMouseCellMotion())
	m.send = func(msg tea.Msg) { p.Send(msg) }
	_, err := p.Run()
	if err == nil && m.again {
		return update.ErrRestart
	}
	return err
}

func (m *Model) Init() tea.Cmd {
	return tea.Batch(textarea.Blink, m.call("index", nil), m.findPlugins, m.findSkills, m.findTrust, m.findUpdate)
}

type (
	newerMsg   update.State
	lookMsg    struct{}
	updatedMsg struct {
		version string
		err     error
	}
)

// findUpdate asks for the newest version now, and again every half hour.
func (m *Model) findUpdate() tea.Msg {
	if m.up == nil {
		return nil
	}
	s, _ := m.up.Check(context.Background())
	return newerMsg(s)
}

type trustMsg bool

func (m *Model) findTrust() tea.Msg {
	raw, _ := m.engine.Call("status", nil, nil)
	var r struct{ Trusted bool }
	_ = json.Unmarshal(raw, &r)
	return trustMsg(r.Trusted)
}

func (m *Model) findPlugins() tea.Msg {
	raw, err := m.engine.Call("plugins", nil, nil)
	var r struct{ Plugins, Connectors []pluginInfo }
	if err != nil || json.Unmarshal(raw, &r) != nil {
		return nil
	}
	out := pluginsMsg{}
	for _, p := range append(r.Plugins, r.Connectors...) {
		if p.On {
			out = append(out, command{"/" + clean(p.Command), clean(p.Args), clean(p.About)})
		}
	}
	return out
}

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

// welcome is the box at the top: who this is, where it works, and what to try.
func (m *Model) welcome() string {
	fox := title.Render("█▄     ▄█\n█████████\n██▄███▄██\n ▀▀█▄█▀▀ ")
	about := m.about
	if about == "" {
		about = "reading the project"
	}
	w := min(m.w-2, 104)
	left := lipgloss.JoinVertical(lipgloss.Center, "", bold.Render("Welcome to Fenvyr"), "", fox, "",
		ansi.Truncate(clean(m.root), max(min(w-42, 44)-2, 24), "…"), dim.Render(about), "")
	tips := []string{
		title.Render("Try this"),
		"/fix " + dim.Render("repairs the errors in this project"),
		"/image " + dim.Render("a red fox in the snow, 4k"),
		"/video " + dim.Render("30s the fox finds its way home"),
		"/sightaud " + dim.Render("looks for security problems"),
		"",
		title.Render("Private"),
		dim.Render("Only connectors you add go online."),
	}
	body := left
	if w >= 76 {
		side := min(w-42, 44)
		line := dim.Render(strings.TrimSuffix(strings.Repeat("│\n", 9), "\n"))
		body = lipgloss.JoinHorizontal(lipgloss.Center, lipgloss.PlaceHorizontal(side, lipgloss.Center, left), line, "  ", strings.Join(tips, "\n"))
	}
	return lipgloss.NewStyle().Border(lipgloss.RoundedBorder()).BorderForeground(accent).Width(max(w, 1)).MaxWidth(max(m.w, 1)).Render(body)
}

// hang writes text after a mark and keeps later lines aligned with the first.
func hang(mark, text string, width int) string {
	in := lipgloss.Width(mark)
	lines := strings.Split(ansi.Wrap(text, max(width-in-1, 8), " "), "\n")
	return mark + strings.Join(lines, "\n"+strings.Repeat(" ", in))
}

// say adds the assistant's words, step adds what it did and what came of it.
func (m *Model) say(text string) { m.log = append(m.log, hang("● ", strings.TrimSpace(text), m.w)) }

func (m *Model) did(ok bool, name, args, text string) {
	dot := green.Render("● ")
	if !ok {
		dot = red.Render("● ")
	}
	head := bold.Render(name)
	if args != "" {
		head += "(" + ansi.Truncate(strings.ReplaceAll(clean(args), "\n", " "), 70, "…") + ")"
	}
	b := hang(dot, head, m.w)
	if text = strings.TrimRight(text, "\n"); text != "" {
		b += "\n" + hang(dim.Render("  ⎿  "), text, m.w)
	}
	m.log = append(m.log, b)
}

// names says what a method does, the way it is shown in the transcript.
var names = map[string]string{"index": "Read project", "errors": "Check", "fix": "Fix", "undo": "Undo", "image": "Draw", "edit": "Edit picture", "video": "Film", "search": "Search", "find": "Find", "symbol": "Look up", "docs": "Read docs", "sightaud": "Audit", "plugins": "Plugins", "plugin": "Plugins", "skills": "Skills", "models": "Models", "watchdog": "Watchdog", "cloud": "Cloud models", "trust": "Allow builds", "untrust": "Ask before builds", "explain": "Explain", "new": "New conversation"}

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
	case pluginsMsg:
		m.plugins = msg
		return m, nil
	case skillsMsg:
		m.skills = msg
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
			var r struct {
				As, File string
				Name     string
				Trusted  bool
				Files    json.RawMessage
				Lines    int64
				Video    bool
				Shots    []struct{ File string }
			}
			_ = json.Unmarshal(msg.raw, &r)
			if r.As != "" {
				msg.method = r.As
			}
			if r.Video && len(r.Shots) > 0 {
				r.File = r.Shots[0].File
			}
			first := msg.method == "index" && m.about == ""
			if msg.method == "index" {
				m.about = plural(string(r.Files), "file") + ", " + many(int(r.Lines), "line")
			}
			switch s := render(msg.method, msg.raw, m.streamed); {
			case first:
			case msg.method == "fix":
				m.fixes(msg.raw)
			case msg.method == "image", msg.method == "video":
				m.did(true, names[msg.method], m.asked, s)
				if art := picture(r.File, min(m.w-6, 96), max(m.h-9, 6)); art != "" {
					m.log = append(m.log, indent(strings.TrimRight(art, "\n")))
				}
			case msg.method == "ask", msg.method == "chat", msg.method == "explain":
				if !m.streamed && r.As != "" {
					m.say(s)
				} else if s != "" {
					m.log = append(m.log, hang(dim.Render("  ⎿  "), s, m.w))
				}
			case s != "":
				name := names[msg.method]
				if name == "" {
					name = msg.method
				}
				m.did(true, name, m.asked, s)
			}
			switch msg.method {
			case "trust":
				m.trusted = true
			case "untrust":
				m.trusted = false
			case "errors":
				m.trusted = r.Trusted
			}
			if msg.method == "plugins" || msg.method == "plugin" {
				m.busy = ""
				m.layout(stick)
				return m, m.findPlugins
			}
		}
		m.busy = ""
		m.layout(stick)
		return m, nil
	case tea.KeyMsg:
		if c, done := m.key(msg); done {
			return m, c
		}
	case tea.MouseMsg:
		var c tea.Cmd
		m.view, c = m.view.Update(msg)
		return m, c
	}
	before := m.input.Value()
	var c tea.Cmd
	m.input, c = m.input.Update(msg)
	if m.input.Value() != before {
		m.pick = 0
		m.layout(m.view.AtBottom())
	}
	return m, c
}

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
			text = menu[m.pick].name
			if menu[m.pick].args != "" && !strings.HasPrefix(menu[m.pick].args, "[") {
				m.input.SetValue(text + " ")
				m.input.CursorEnd()
				m.layout(false)
				return nil, true
			}
		}
		if text == "" || m.busy != "" {
			return nil, true
		}
		m.history = append(m.history, hideKey(text))
		m.hpos = len(m.history)
		m.input.Reset()
		return m.submit(text), true
	}
	return nil, false
}

var pastedError = regexp.MustCompile(`(?i)(traceback \(most recent|panicked at|goroutine \d+ \[|error\[E\d{4}\]|\b\w*(error|exception)\b.*:|\bTS\d{4}\b|segmentation fault|undefined reference|\.\w{1,4}:\d+:\d+)`)

var cloudKey = regexp.MustCompile(`\bfv_[\w-]{8,}`)

// hideKey keeps the key for the cloud models off the screen.
func hideKey(text string) string { return cloudKey.ReplaceAllString(text, "fv_…") }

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
		if connect.Find(name[1:]) != nil {
			return m.call("plugin_run", map[string]any{"command": name[1:], "text": rest})
		}
		// The engine knows every skill, also by its longer name, /repository:skill.
		if len(m.skills) > 0 {
			return m.call("plugin_run", map[string]any{"command": name[1:], "text": rest})
		}
		m.log = append(m.log, "There is no command "+clean(name)+". Type /help to see them all.")
	}
	return nil
}

// commands lists the built-in commands and the ones plugins add.
func (m *Model) commands() []command {
	return append(commands[:len(commands):len(commands)], m.plugins...)
}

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

func (m *Model) menuView() string {
	ms := m.matches()
	if len(ms) == 0 {
		return ""
	}
	m.pick = min(m.pick, len(ms)-1)
	// Leave room for the header, one line of text, the input and the status.
	show := max(1, min(8, m.h-m.input.Height()-5))
	from := max(0, min(m.pick-show/2, len(ms)-show))
	var b strings.Builder
	for i, c := range ms[from:min(from+show, len(ms))] {
		line := fmt.Sprintf("  %-14s %s", c.name, c.about)
		if from+i == m.pick {
			line = title.Render(line)
		} else {
			line = dim.Render(line)
		}
		b.WriteString(ansi.Truncate(line, m.w, "…") + "\n")
	}
	return b.String()
}

// foot is the part below the conversation: the work line, the input between
// two lines, and the command menu or the status under it.
func (m *Model) foot() string {
	rule := dim.Render(strings.Repeat("─", max(m.w, 1)))
	work := ""
	if m.busy != "" {
		s := m.step
		if s == "" {
			s = "thinking"
		}
		if r := []rune(s); unicode.IsLetter(r[0]) {
			r[0] = unicode.ToUpper(r[0])
			s = string(r)
		}
		work = m.spin.View() + " " + title.Render(s+"…") + dim.Render(fmt.Sprintf(" (%ds · esc to interrupt)", int(time.Since(m.started).Seconds())))
	}
	under := m.menuView()
	if under == "" {
		builds := "builds: ask first"
		if m.trusted {
			builds = "builds: allowed"
		}
		model := m.model
		if model == "" {
			model = "auto model"
		}
		l, r := "  ? for shortcuts", builds+" · "+clean(model)+"  "
		under = ansi.Truncate(dim.Render(l+strings.Repeat(" ", max(m.w-lipgloss.Width(l)-lipgloss.Width(r), 2))+r), m.w, "…")
	}
	return ansi.Truncate(work, m.w, "…") + "\n" + rule + "\n" + m.input.View() + "\n" + rule + "\n" + strings.TrimRight(under, "\n")
}

func (m *Model) layout(bottom bool) {
	if !m.ready {
		return
	}
	// The input grows with what is typed, up to eight lines.
	m.input.SetHeight(min(max(strings.Count(ansi.Wrap(m.input.Value(), max(m.w-4, 1), " "), "\n")+1, 1), min(8, max(m.h/3, 1))))
	m.view.Width = m.w
	m.view.Height = max(m.h-strings.Count(m.foot(), "\n")-1, 1)
	parts := append([]string{m.welcome()}, m.log...)
	if m.stream.Len() > 0 {
		parts = append(parts, hang("● ", clean(m.stream.String()), m.w))
	}
	m.view.SetContent(ansi.Wrap(strings.Join(parts, "\n\n"), max(m.w, 1), " "))
	if bottom {
		m.view.GotoBottom()
	}
}

func (m *Model) View() string {
	if !m.ready {
		return ""
	}
	return m.view.View() + "\n" + m.foot()
}
