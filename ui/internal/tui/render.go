package tui

import (
	"encoding/json"
	"fmt"
	"regexp"
	"strconv"
	"strings"

	"github.com/charmbracelet/lipgloss"
	"github.com/charmbracelet/x/ansi"
)

var (
	accent  = lipgloss.AdaptiveColor{Light: "#A45A10", Dark: "#E8A857"}
	muted   = lipgloss.AdaptiveColor{Light: "#6F6F6F", Dark: "#8C8C8C"}
	title   = lipgloss.NewStyle().Bold(true).Foreground(accent)
	dim     = lipgloss.NewStyle().Foreground(muted)
	bold    = lipgloss.NewStyle().Bold(true)
	red     = lipgloss.NewStyle().Foreground(lipgloss.AdaptiveColor{Light: "#B91C1C", Dark: "#F87171"})
	yellow  = lipgloss.NewStyle().Foreground(lipgloss.AdaptiveColor{Light: "#A16207", Dark: "#FBBF24"})
	green   = lipgloss.NewStyle().Foreground(lipgloss.AdaptiveColor{Light: "#15803D", Dark: "#4ADE80"})
	asked   = lipgloss.NewStyle().Background(lipgloss.AdaptiveColor{Light: "#EEEEEE", Dark: "#303030"})
	added   = lipgloss.NewStyle().Background(lipgloss.AdaptiveColor{Light: "#DDF4E3", Dark: "#143D22"})
	removed = lipgloss.NewStyle().Background(lipgloss.AdaptiveColor{Light: "#FBE1E1", Dark: "#4A1E1E"})
	blue    = lipgloss.NewStyle().Foreground(lipgloss.AdaptiveColor{Light: "#1D4ED8", Dark: "#93C5FD"})
	control = regexp.MustCompile("\x1b\\[[0-9;?]*[ -/]*[@-~]|\x1b\\][^\x07\x1b]*(?:\x07|\x1b\\\\)|[\x00-\x08\x0b-\x1f\x7f]|\u009b")
)

// clean removes control codes, so text from a project file cannot recolour,
// move or retitle the user's terminal.
func clean(s string) string {
	return control.ReplaceAllString(strings.ReplaceAll(s, "\t", "    "), "")
}

type place struct {
	File string `json:"file"`
	Line int    `json:"line"`
	Text string `json:"text"`
}

func (p place) String() string { return blue.Render(clean(fmt.Sprintf("%s:%d", p.File, p.Line))) }

type diagnostic struct {
	place
	Col      int    `json:"col"`
	Severity string `json:"severity"`
	Code     string `json:"code"`
	Message  string `json:"message"`
	Source   string `json:"source"`
	Help     string `json:"help"`
}

type pluginInfo struct {
	Name, Command, Args, About string
	On, Bundled                bool
}

type skillInfo struct{ Call, About string }

type repoInfo struct {
	Short, About string
	Count        int
}

type result struct {
	Repos          []repoInfo
	Skills         []skillInfo
	File           string
	Width, Height  int
	Length         float64
	Shots          []struct{ Caption string }
	Plugins        []pluginInfo
	Connectors     []pluginInfo
	Added          *pluginInfo `json:"added_plugin"`
	RemovedPlugin  string      `json:"removed_plugin"`
	Files, Symbols json.RawMessage
	Lines          int64
	Updated        int
	Removed        int
	Skipped        json.RawMessage
	Seconds        float64
	Languages      [][2]any
	Hits           []place
	Diagnostics    []diagnostic
	Ran            []string
	Trusted        bool
	Fixed, Total   int
	Message        string
	Restored       []string
	Root           string
	Results        []struct {
		Fixed    bool
		Target   diagnostic
		Attempts []struct {
			Method, Reason string
			OK             bool
			Seconds        float64
		}
		Diff       string
		VerifiedBy string `json:"verified_by"`
		Note       string
	}
	Findings []struct {
		place
		Rule, Severity, Title, Fix string
		CWE                        int
	}
	Counts map[string]int
	Rules  int
	Frames []place
	Docs   []struct{ Title, Source, Body string }
	Models []struct {
		Name  string
		About string
		Bytes int64
	}
	Circuits []struct{ Name, State, Says string }
	Cloud    []cloudModel
	// Connected and what follows describe the cloud models.
	Connected bool
	Until     string
	Used      int
	Problem   string
	Limits    struct{ CPU, GPU, Heat int }
	Log       string
	Answer    string
	Sources   []string
	Usage     *struct {
		Model   string
		Tokens  int
		Seconds float64
	}
}

func severity(s string) string {
	switch s {
	case "critical", "high", "error":
		return red.Bold(true).Render(s)
	case "medium", "warning":
		return yellow.Render(s)
	}
	return dim.Render(s)
}

func first(s string, n int) string {
	l := strings.Split(strings.TrimSpace(clean(s)), "\n")
	if len(l) > n {
		l = append(l[:n], dim.Render("..."))
	}
	return strings.Join(l, "\n")
}

func indent(s string) string { return "    " + strings.ReplaceAll(s, "\n", "\n    ") }

var hunk = regexp.MustCompile(`^@@ -(\d+)(?:,\d+)? \+(\d+)`)

// diff numbers the lines of a change and colours the ones that differ.
func diff(d string, width int) (text string, plus, minus int) {
	var b strings.Builder
	was, now, seen := 0, 0, false
	for l := range strings.SplitSeq(strings.TrimRight(clean(d), "\n"), "\n") {
		if h := hunk.FindStringSubmatch(l); h != nil {
			was, _ = strconv.Atoi(h[1])
			now, _ = strconv.Atoi(h[2])
			if seen {
				b.WriteString(dim.Render("     ...") + "\n")
			}
			seen = true
			continue
		}
		if !seen || strings.HasPrefix(l, "\\") {
			continue
		}
		mark, code := " ", l
		if l != "" {
			mark, code = l[:1], l[1:]
		}
		n, style := now, lipgloss.NewStyle()
		switch mark {
		case "+":
			style, now, plus = added, now+1, plus+1
		case "-":
			n, style, was, minus = was, removed, was+1, minus+1
		default:
			was, now = was+1, now+1
		}
		row := ansi.Truncate(fmt.Sprintf("%5d %s %s", n, mark, code), width, "…")
		b.WriteString(style.Render(row+strings.Repeat(" ", max(width-lipgloss.Width(row), 0))) + "\n")
	}
	return strings.TrimRight(b.String(), "\n"), plus, minus
}

func many(n int, word string) string { return plural(strconv.Itoa(n), word) }

func plural(n, word string) string {
	if n != "1" {
		word += "s"
	}
	return n + " " + word
}

// fixes shows each repair as a step of its own, with the change below it.
func (m *Model) fixes(raw json.RawMessage) {
	var r result
	if json.Unmarshal(raw, &r) != nil {
		return
	}
	for _, x := range r.Results {
		tried := make([]string, 0, len(x.Attempts))
		for _, a := range x.Attempts {
			if !a.OK {
				tried = append(tried, dim.Render(fmt.Sprintf("%s did not work: %s", a.Method, first(a.Reason, 1))))
			}
		}
		at := fmt.Sprintf("%s:%d", x.Target.File, x.Target.Line)
		if !x.Fixed {
			s := red.Render("Not fixed: ") + first(x.Target.Message, 1)
			if x.Note != "" {
				tried = append(tried, clean(x.Note))
			}
			m.did(false, "Fix", at, strings.Join(append([]string{s}, tried...), "\n"))
			continue
		}
		d, plus, minus := diff(x.Diff, max(min(m.w-8, 110), 10))
		s := fmt.Sprintf("Added %s, removed %s. Proved by %s", many(plus, "line"), many(minus, "line"), clean(x.VerifiedBy))
		m.did(true, "Update", at, dim.Render(first(x.Target.Message, 1))+"\n"+strings.Join(append(tried, s), "\n")+"\n"+d)
	}
	switch {
	case r.Message != "":
		m.say(clean(r.Message))
	case r.Total == 0:
		m.say("There are no errors to fix.")
	default:
		s := bold.Render(fmt.Sprintf("%d of %d fixed.", r.Fixed, r.Total))
		if r.Fixed > 0 {
			s += " Read the changes before you keep them. /undo takes back the newest one."
		}
		m.say(s)
	}
}

// render turns an engine result into text for the transcript.
func render(method string, raw json.RawMessage, streamed bool) string {
	var r result
	if err := json.Unmarshal(raw, &r); err != nil {
		return red.Render("The engine sent something this version cannot read: " + err.Error())
	}
	var b strings.Builder
	p := func(f string, a ...any) { fmt.Fprintf(&b, f+"\n", a...) }
	switch method {
	case "index":
		p("%s %s, %s, %s in %.2fs", green.Render("Indexed"), plural(string(r.Files), "file"), plural(fmt.Sprint(r.Lines), "line"), plural(string(r.Symbols), "symbol"), r.Seconds)
		for i, l := range r.Languages {
			if i == 8 {
				break
			}
			p("    %-12v %.0f lines", l[0], l[1])
		}
	case "search", "find":
		for _, h := range r.Hits {
			p("%s  %s", h.place(), clean(h.Text))
		}
		if len(r.Hits) == 0 {
			p("Nothing found.")
		}
	case "symbol":
		var s []struct {
			place
			Name, Kind string
		}
		_ = json.Unmarshal(r.Symbols, &s)
		for _, h := range s {
			p("%s  %s %s", h.place, dim.Render(h.Kind), clean(h.Name))
		}
		if len(s) == 0 {
			p("Nothing found.")
		}
	case "errors":
		errs := 0
		for i, d := range r.Diagnostics {
			if d.Severity == "error" {
				errs++
			}
			if i >= 40 {
				continue
			}
			p("%s  %s: %s %s", d.place, severity(d.Severity), clean(d.Message), dim.Render(clean(d.Code)))
			if d.Text != "" {
				p("    %s", dim.Render(clean(d.Text)))
			}
			if d.Help != "" {
				p("    help: %s", first(d.Help, 2))
			}
		}
		if n := len(r.Diagnostics) - 40; n > 0 {
			p("... and %d more", n)
		}
		p("%s, %s", bold.Render(many(errs, "error")), many(len(r.Diagnostics)-errs, "warning"))
		for _, s := range r.Ran {
			p("    %s %s", green.Render("checked"), clean(s))
		}
		var skipped []string
		_ = json.Unmarshal(r.Skipped, &skipped)
		for _, s := range skipped {
			p("    %s %s", yellow.Render("not checked"), clean(s))
		}
		if !r.Trusted && len(skipped) > 0 {
			p("%s", dim.Render("Type /trust to allow full compiler checks in this folder."))
		}
		if errs > 0 {
			p("%s", dim.Render("Type /fix to repair them, or /fix FILE:LINE for one."))
		}
	case "undo":
		p("Restored %s", clean(strings.Join(r.Restored, ", ")))
	case "sightaud":
		for i, f := range r.Findings {
			if i == 40 {
				p("... and %d more. For all of them run: fenvyr sightaud --format md", len(r.Findings)-40)
				break
			}
			p("%s %s  %s  %s", severity(f.Severity), dim.Render(f.Rule), f.place, clean(f.Title))
			p("    %s", dim.Render(clean(f.Text)))
			p("    fix: %s", clean(f.Fix))
		}
		p("%s, %d high, %d medium, %d low in %s (%s, %d rules)", bold.Render(fmt.Sprintf("%d critical", r.Counts["critical"])), r.Counts["high"], r.Counts["medium"], r.Counts["low"], plural(string(r.Files), "file"), plural(fmt.Sprint(r.Lines), "line"), r.Rules)
	case "docs", "facts":
		for _, f := range r.Frames {
			p("%s  %s", f, clean(f.Text))
		}
		for _, d := range r.Docs {
			p("%s %s\n%s", bold.Render(clean(d.Title)), dim.Render(clean(d.Source)), indent(first(d.Body, 12)))
		}
		if b.Len() == 0 && method == "docs" {
			p("Nothing found in the offline documentation.")
		}
	case "new":
		p("A new conversation. What was said before is forgotten.")
	case "image":
		p("%s %s", green.Render("Drawn"), clean(r.File))
		p("%s", dim.Render(fmt.Sprintf("%d x %d pixels, %.0f seconds, on this computer. /edit changes it.", r.Width, r.Height, r.Seconds)))
	case "video":
		for _, s := range r.Shots {
			if s.Caption != "" {
				p("    %s", clean(s.Caption))
			}
		}
		p("%s %s", green.Render("Filmed"), clean(r.File))
		p("%s", dim.Render(fmt.Sprintf("%.0f seconds long, made in %.0f seconds, on this computer", r.Length, r.Seconds)))
	case "plugins", "plugin":
		if r.Added != nil {
			p("%s %s. Use it with /%s", green.Render("Added"), clean(r.Added.Name), clean(r.Added.Command))
		}
		if r.RemovedPlugin != "" {
			p("Removed %s", clean(r.RemovedPlugin))
		}
		for _, g := range r.Plugins {
			state := green.Render("on ")
			if !g.On {
				state = dim.Render("off")
			}
			p("%s  %s  %s", state, title.Render(fmt.Sprintf("/%-12s", clean(g.Command))), clean(g.About))
		}
		if len(r.Connectors) > 0 {
			p("\n%s", dim.Render("Online. They get only what you send them. Connect one in a terminal: fenvyr connect NAME"))
		}
		for _, g := range r.Connectors {
			state := green.Render("on ")
			if !g.On {
				state = dim.Render("off")
			}
			p("%s  %s  %s", state, title.Render(fmt.Sprintf("/%-12s", clean(g.Command))), clean(g.About))
		}
	case "skills":
		for _, g := range r.Repos {
			p("%s %s  %s", title.Render(fmt.Sprintf("%-26s", clean(g.Short))), dim.Render(fmt.Sprintf("%3d", g.Count)), clean(g.About))
		}
		for _, k := range r.Skills {
			p("%s  %s", title.Render(fmt.Sprintf("/%-32s", clean(k.Call))), dim.Render(clean(k.About)))
		}
		switch {
		case len(r.Repos) > 0:
			p("%s", dim.Render("See the skills of one with /skills NAME, or search: /skills landing page"))
		case len(r.Skills) == 0:
			p("No skill fits these words.")
		}
	case "explain", "ask", "chat":
		if !streamed && r.Answer != "" {
			p("%s", clean(r.Answer))
		}
		if len(r.Sources) > 0 {
			p("%s", dim.Render("Read: "+clean(strings.Join(r.Sources, ", "))))
		}
		if u := r.Usage; u != nil && u.Seconds == 0 && u.Model != "" {
			p("%s", dim.Render("Answered by "+clean(u.Model)))
		}
		if u := r.Usage; u != nil && u.Seconds > 0 {
			p("%s", dim.Render(fmt.Sprintf("%s, %.0f tokens a second, %s", u.Model, float64(u.Tokens)/u.Seconds, where(u.Model))))
		}
	case "models":
		for _, m := range r.Models {
			p("%s  %s", m.Name, dim.Render(fmt.Sprintf("%d MB", m.Bytes/1e6)))
		}
		for _, m := range r.Cloud {
			p("%s  %s", clean(m.Name), dim.Render("in the cloud. "+clean(m.About)))
		}
		if len(r.Models)+len(r.Cloud) == 0 {
			p("No models are installed. Put a .gguf file in ~/.fenvyr/models")
		}
	case "cloud":
		switch {
		case !r.Connected:
			p("The cloud models are not connected, and nothing is sent to them. With a key: /cloud connect ADDRESS KEY")
		case r.Problem != "":
			p("%s", yellow.Render(clean(r.Problem)))
		default:
			day, _, _ := strings.Cut(r.Until, "T")
			p("Connected until %s, %d%% of this month used. Choose one with /model cloud/strong", clean(day), r.Used)
		}
		if r.Connected {
			for _, m := range r.Models {
				p("%s  %s", clean(m.Name), dim.Render(clean(m.About)))
			}
			p("%s", dim.Render("Questions for a cloud model, and the code they need, leave this computer."))
		}
	case "watchdog":
		for _, c := range r.Circuits {
			paint := map[string]lipgloss.Style{"ok": green, "slow": yellow, "open": red}
			style, known := paint[c.State]
			if !known {
				style = dim
			}
			p("%s %s", style.Render(fmt.Sprintf("%-14s", clean(c.Name))), clean(c.Says))
		}
		p("%s", dim.Render(fmt.Sprintf("Limits: processor %d%%, graphics card %d%%, heat %d °C. Change one: /watchdog cpu 60", r.Limits.CPU, r.Limits.GPU, r.Limits.Heat)))
		p("%s", dim.Render("Log: "+clean(r.Log)))
	case "trust":
		p("%s Builds may now run in %s", green.Render("Trusted."), clean(r.Root))
	case "untrust":
		p("Builds will no longer run in %s", clean(r.Root))
	}
	return strings.TrimRight(b.String(), "\n")
}

type cloudModel struct{ Name, About string }

// where says which computer answered.
func where(model string) string {
	if strings.HasPrefix(model, "cloud/") {
		return "in the cloud"
	}
	return "on this computer"
}

// place lets hits print themselves without repeating the conversion above.
func (p place) place() string { return p.String() }
