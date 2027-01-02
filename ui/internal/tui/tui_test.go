package tui

import (
	"context"
	"encoding/json"
	"errors"
	"image"
	"image/color"
	"image/draw"
	"image/png"
	"os"
	"path/filepath"
	"strings"
	"testing"

	tea "github.com/charmbracelet/bubbletea"
	"github.com/charmbracelet/x/ansi"

	"github.com/Zubair-hussain/fenvyr/ui/internal/engine"
	"github.com/Zubair-hussain/fenvyr/ui/internal/update"
)

type fake struct {
	method    string
	params    map[string]any
	reply     string
	err       error
	cancelled bool
}

func (f *fake) Call(m string, p map[string]any, _ func(engine.Event)) (json.RawMessage, error) {
	f.method, f.params = m, p
	return json.RawMessage(f.reply), f.err
}
func (f *fake) Cancel() { f.cancelled = true }

func screen(t *testing.T, f *fake) *Model {
	t.Helper()
	m := New(f, "C:/work/shop")
	m.Update(tea.WindowSizeMsg{Width: 80, Height: 24})
	return m
}

func enter(m *Model, text string) {
	m.input.SetValue(text)
	_, c := m.Update(tea.KeyMsg{Type: tea.KeyEnter})
	run(m, c)
}

// run carries out commands the way Bubble Tea would, without the spinner.
func run(m *Model, c tea.Cmd) {
	if c == nil {
		return
	}
	switch msg := c().(type) {
	case tea.BatchMsg:
		for _, c := range msg {
			run(m, c)
		}
	case resultMsg:
		m.Update(msg)
	}
}

func TestTextGoesToTheRightCommand(t *testing.T) {
	for text, want := range map[string]string{
		"where is login checked?":                          "talk",
		"thread 'main' panicked at src/main.rs:4:5:\nboom": "explain",
		"TypeError: x is not a function":                   "explain",
		"/image a red fox":                                 "image",
		"/plugin off review":                               "plugin",
		"/errors":                                          "errors",
		"/fix":                                             "fix",
	} {
		f := &fake{reply: "{}"}
		enter(screen(t, f), text)
		if f.method != want {
			t.Errorf("%q ran %q, want %q", text, f.method, want)
		}
	}
	f := &fake{reply: "{}"}
	enter(screen(t, f), "/fix run go test ./...")
	if f.params["run"] != "go test ./..." {
		t.Errorf("got %v", f.params)
	}
}

func TestResultsAndProblemsAreShown(t *testing.T) {
	f := &fake{reply: `{"diagnostics":[{"file":"a.go","line":3,"col":1,"severity":"error","message":"undefined: x"}],"ran":["go in ."],"skipped":["tsc: missing"]}`}
	m := screen(t, f)
	enter(m, "/errors")
	out := ansi.Strip(m.View())
	for _, want := range []string{"a.go:3", "undefined: x", "1 error, 0 warnings", "not checked tsc: missing", "/trust"} {
		if !strings.Contains(out, want) {
			t.Errorf("%q is missing from\n%s", want, out)
		}
	}
	f.err = errors.New("disk full")
	enter(m, "/index")
	if !strings.Contains(ansi.Strip(m.View()), "disk full") {
		t.Error("the error is not shown")
	}
}

func TestEveryLineFitsTheWindow(t *testing.T) {
	for _, size := range [][2]int{{80, 24}, {40, 12}, {120, 40}} {
		f := &fake{reply: `{"hits":[{"file":"` + strings.Repeat("long/", 40) + `a.go","line":3,"text":"` + strings.Repeat("word ", 60) + `"}]}`}
		m := screen(t, f)
		m.Update(tea.WindowSizeMsg{Width: size[0], Height: size[1]})
		enter(m, "/search x")
		m.input.SetValue("/")
		m.layout(true)
		lines := strings.Split(m.View(), "\n")
		if len(lines) > size[1] {
			t.Errorf("%v: %d lines", size, len(lines))
		}
		for _, l := range lines {
			if w := ansi.StringWidth(l); w > size[0] {
				t.Errorf("%v: line is %d wide: %q", size, w, ansi.Strip(l))
			}
		}
	}
}

func TestEscapeStopsWorkAndDoesNotQuit(t *testing.T) {
	f := &fake{}
	m := screen(t, f)
	m.busy = "ask"
	if _, c := m.Update(tea.KeyMsg{Type: tea.KeyEsc}); c != nil || !f.cancelled {
		t.Error("Esc should cancel the running call")
	}
}

func TestProjectTextCannotControlTheTerminal(t *testing.T) {
	got := clean("a\x1b[2Jb\x1b]0;owned\x07c\x07\rd\te")
	if got != "abcd    e" {
		t.Errorf("got %q", got)
	}
}

func TestPluginCommandsAppearAndRun(t *testing.T) {
	f := &fake{reply: `{"plugins":[{"name":"sightaud","command":"sightaud","args":"[path]","about":"Audit","on":true},{"name":"x","command":"hidden","on":false}]}`}
	m := screen(t, f)
	m.Update(m.findPlugins())
	m.input.SetValue("/sig")
	if got := m.matches(); len(got) != 1 || got[0].name != "/sightaud" {
		t.Fatalf("menu shows %v", got)
	}
	enter(m, "/sightaud src")
	if f.method != "plugin_run" || f.params["command"] != "sightaud" || f.params["text"] != "src" {
		t.Errorf("ran %q with %v", f.method, f.params)
	}
	f.method = ""
	enter(m, "/hidden")
	if f.method != "" {
		t.Errorf("a plugin that is off was run")
	}
}

func TestSkillsAppearAndRun(t *testing.T) {
	f := &fake{reply: `{"skills":[{"call":"brand-voice","about":"Long"},{"call":"brand","about":"Short"},{"call":"acme:brand","about":"Other"}]}`}
	m := screen(t, f)
	m.Update(m.findSkills())
	m.input.SetValue("/brand")
	if got := m.matches(); len(got) != 2 || got[0].name != "/brand" {
		t.Fatalf("menu shows %v", got)
	}
	for _, name := range []string{"brand", "acme:brand", "acme:other"} {
		enter(m, "/"+name+" a bakery")
		if f.method != "plugin_run" || f.params["command"] != name || f.params["text"] != "a bakery" {
			t.Errorf("ran %q with %v", f.method, f.params)
		}
	}
	enter(m, "/skills landing page")
	if f.method != "skills" || f.params["text"] != "landing page" {
		t.Errorf("ran %q with %v", f.method, f.params)
	}
	got := ansi.Strip(render("skills", json.RawMessage(`{"repos":[{"short":"acme","about":"Tools\u001b[2J","count":3}]}`), false))
	if !strings.Contains(got, "acme") || !strings.Contains(got, "Tools") || strings.Contains(got, "\x1b") {
		t.Errorf("got %q", got)
	}
}

func TestTheWatchdogShowsEveryCircuit(t *testing.T) {
	f := &fake{reply: `{"as":"watchdog","circuits":[{"name":"heat","state":"slow","says":"graphics card 82 °C"},{"name":"battery","state":"not_measured","says":"no\u001b[2J battery"}],"limits":{"cpu":80,"gpu":70,"heat":75},"log":"watchdog.log"}`}
	m := screen(t, f)
	enter(m, "/watchdog gpu 70")
	if f.method != "watchdog" || f.params["text"] != "gpu 70" {
		t.Errorf("ran %q with %v", f.method, f.params)
	}
	got := ansi.Strip(render("watchdog", json.RawMessage(f.reply), false))
	for _, want := range []string{"heat", "graphics card 82 °C", "no battery", "processor 80%, graphics card 70%, heat 75 °C", "watchdog.log"} {
		if !strings.Contains(got, want) {
			t.Errorf("%q is missing in\n%s", want, got)
		}
	}
}

func TestTheCloudKeyIsSentButNeverShown(t *testing.T) {
	f := &fake{reply: `{"as":"cloud","connected":true,"until":"2027-02-01T10:00:00Z","used":12,"models":[{"name":"cloud/strong","about":"hard problems"}]}`}
	m, key := screen(t, f), "fv_"+strings.Repeat("a", 43)
	enter(m, "/cloud connect https://a.b "+key)
	if f.method != "cloud" || f.params["text"] != "connect https://a.b "+key {
		t.Errorf("ran %q with %v", f.method, f.params)
	}
	if strings.Contains(strings.Join(m.log, "\n")+m.asked+strings.Join(m.history, "\n")+m.View(), key) {
		t.Error("the key is on the screen")
	}
	got := ansi.Strip(render("cloud", json.RawMessage(f.reply), false))
	for _, want := range []string{"until 2027-02-01, 12%", "cloud/strong", "leave this computer"} {
		if !strings.Contains(got, want) {
			t.Errorf("%q is missing in\n%s", want, got)
		}
	}
}

func TestPicturesAreDrawnWithBlocks(t *testing.T) {
	img := image.NewRGBA(image.Rect(0, 0, 64, 32))
	draw.Draw(img, img.Bounds(), image.NewUniform(color.RGBA{200, 30, 40, 255}), image.Point{}, draw.Src)
	path := filepath.Join(t.TempDir(), "a.png")
	f, err := os.Create(path)
	if err != nil {
		t.Fatal(err)
	}
	_ = png.Encode(f, img)
	_ = f.Close()
	got := picture(path, 20, 30)
	if strings.Count(got, "\n") != 5 || !strings.Contains(got, "38;2;200;30;40") {
		t.Errorf("got %q", got)
	}
	if picture(path+"x", 20, 30) != "" {
		t.Error("a missing file must draw nothing")
	}
}

func TestTheMenuShowsEveryChoiceItHasRoomFor(t *testing.T) {
	m := screen(t, &fake{reply: "{}"})
	m.input.SetValue("/")
	m.layout(true)
	out := ansi.Strip(m.View())
	for _, want := range []string{"/errors", "/fix", "/undo", "/image", "/edit", "/video"} {
		if !strings.Contains(out, want) {
			t.Errorf("%s is missing from\n%s", want, out)
		}
	}
}

func TestChangesAreNumbered(t *testing.T) {
	got, plus, minus := diff("--- a/x\n+++ b/x\n@@ -4,3 +4,3 @@\n a\n-b\n+c\n d\n", 30)
	if plus != 1 || minus != 1 || !strings.Contains(ansi.Strip(got), "    5 - b") || !strings.Contains(ansi.Strip(got), "    5 + c") || !strings.Contains(ansi.Strip(got), "    6   d") {
		t.Errorf("got +%d -%d\n%s", plus, minus, ansi.Strip(got))
	}
}

func TestTheWelcomeFitsNarrowScreens(t *testing.T) {
	m := screen(t, &fake{reply: "{}"})
	for _, w := range []int{30, 60, 80, 92, 120} {
		m.Update(tea.WindowSizeMsg{Width: w, Height: 40})
		for l := range strings.SplitSeq(ansi.Strip(m.welcome()), "\n") {
			if n := ansi.StringWidth(l); n > w {
				t.Errorf("a line is %d wide on a screen of %d: %q", n, w, l)
			}
		}
		if box := ansi.Strip(m.welcome()); strings.Contains(box, "/video") && !strings.Contains(box, "the fox finds its way home") {
			t.Errorf("the tips are broken at %d:\n%s", w, box)
		}
	}
}

type updater struct {
	state     update.State
	err       error
	installed bool
}

func (u *updater) Check(context.Context) (update.State, error) { return u.state, nil }
func (u *updater) Install(context.Context) (string, error) {
	u.installed = true
	return u.state.Latest, u.err
}

func TestANewVersionIsOfferedOnceAndInstalledWhenAsked(t *testing.T) {
	u := &updater{state: update.State{Current: "0.1.2", Latest: "0.1.3", Newer: true, Can: true}}
	m := screen(t, &fake{reply: "{}"})
	m.up = u
	m.Update(m.findUpdate())
	m.Update(m.findUpdate())
	if n := strings.Count(ansi.Strip(strings.Join(m.log, "\n")), "Fenvyr 0.1.3 is ready. Type /update"); n != 1 || u.installed {
		t.Errorf("offered %d times, installed %v", n, u.installed)
	}
	finish := func() {
		m.input.SetValue("/update")
		_, c := m.Update(tea.KeyMsg{Type: tea.KeyEnter})
		for _, c := range c().(tea.BatchMsg) {
			if msg, ok := c().(updatedMsg); ok {
				m.Update(msg)
			}
		}
	}
	u.err = errors.New("no internet")
	if finish(); m.again || m.busy != "" || !strings.Contains(ansi.Strip(strings.Join(m.log, "\n")), "no internet") {
		t.Error("a failed update was not reported")
	}
	u.err = nil
	if finish(); !m.again {
		t.Error("the new version is not started")
	}
}

func TestConnectorsAreCommandsInTheTerminal(t *testing.T) {
	f := &fake{reply: `{"answer":"Hello.","as":"ask","usage":{"model":"gpt-test, online"}}`}
	m := screen(t, f)
	enter(m, "/openai hi there")
	if f.method != "plugin_run" || f.params["command"] != "openai" || f.params["text"] != "hi there" {
		t.Errorf("%s %v", f.method, f.params)
	}
	if got := ansi.Strip(strings.Join(m.log, "\n")); !strings.Contains(got, "Answered by gpt-test, online") {
		t.Error(got)
	}
	f.method = ""
	if enter(m, "/nonsense"); f.method != "" {
		t.Error("an unknown command was sent")
	}
}
