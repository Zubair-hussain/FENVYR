// Package connect links Fenvyr to online services the user has an account
// with, such as Claude, Figma and GitHub.
//
// Nothing here runs by itself. A service is used only after the user connected
// it, only when they type its command, and it gets only what they typed and the
// files they named with an @. The engine has no part in it and stays offline.
package connect

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/http"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"sync"
	"time"
	"unicode/utf8"

	"github.com/Zubair-hussain/fenvyr/ui/internal/engine"
	"github.com/Zubair-hussain/fenvyr/ui/internal/home"
)

// Engine is the part of the engine client this package needs.
type Engine interface {
	Call(method string, params map[string]any, onEvent func(engine.Event)) (json.RawMessage, error)
	Cancel()
}

// Field is something the user has to fill in to connect.
type Field struct {
	Name   string `json:"name"`
	Label  string `json:"label"`
	Secret bool   `json:"secret"`
}

// Service is one connector.
type Service struct {
	Name   string  `json:"name"`
	Title  string  `json:"title"`
	About  string  `json:"about"`
	Args   string  `json:"args"`
	How    string  `json:"how"`
	Link   string  `json:"link"`
	Fields []Field `json:"fields"`
	// env names a variable that may hold the key instead.
	env string
	// connect proves that what was filled in works. It may add to it.
	connect func(ctx context.Context, h *Hub, with map[string]string, tell func(string)) error
	run     func(ctx context.Context, h *Hub, text string, emit func(event string, data any)) (result, error)
}

type result struct {
	Answer  string         `json:"answer"`
	Sources []string       `json:"sources"`
	Name    string         `json:"name,omitempty"`
	File    string         `json:"file,omitempty"`
	Usage   map[string]any `json:"usage,omitempty"`
	As      string         `json:"as"`
}

// Services lists every connector, in the order they are shown.
var Services []*Service

func init() {
	claude.run, openai.run, figma.run, canva.run = askClaude, askOpenAI, readFigma, useCanva
	github.run, gitlab.run, notion.run, slack.run = useGitHub, useGitLab, useNotion, useSlack
	Services = []*Service{claude, openai, figma, canva, github, gitlab, notion, slack}
}

// Find returns the connector with this name, or nil.
func Find(name string) *Service {
	for _, s := range Services {
		if s.Name == name {
			return s
		}
	}
	return nil
}

/* ---------- Keys ---------- */

var keysMu sync.Mutex

func keysFile() string { return filepath.Join(home.Dir(), "connect.json") }

func readKeys() map[string]map[string]string {
	all := map[string]map[string]string{}
	if b, err := os.ReadFile(keysFile()); err == nil {
		_ = json.Unmarshal(b, &all)
	}
	return all
}

// keys returns what is saved for a service, or the key from its variable.
func keys(s *Service) map[string]string {
	keysMu.Lock()
	defer keysMu.Unlock()
	if k := readKeys()[s.Name]; len(k) > 0 {
		return k
	}
	if v := strings.TrimSpace(os.Getenv(s.env)); s.env != "" && v != "" {
		return map[string]string{"key": v}
	}
	return nil
}

func saveKeys(s *Service, k map[string]string) error {
	keysMu.Lock()
	defer keysMu.Unlock()
	all := readKeys()
	if k == nil {
		delete(all, s.Name)
	} else {
		all[s.Name] = k
	}
	return home.Write(keysFile(), all)
}

/* ---------- The hub ---------- */

type turn struct {
	me   bool
	text string
}

// Hub answers the commands of the connectors and passes everything else on.
type Hub struct {
	Engine
	root string
	// open shows a page in the user's own browser.
	open   func(url string)
	mu     sync.Mutex
	cancel context.CancelFunc
	said   map[string][]turn
}

// Wrap puts the connectors in front of an engine.
func Wrap(e Engine, root string, open func(url string)) *Hub {
	return &Hub{Engine: e, root: root, open: open, said: map[string][]turn{}}
}

// Close ends the engine behind it.
func (h *Hub) Close() {
	h.Cancel()
	if c, ok := h.Engine.(interface{ Close() }); ok {
		c.Close()
	}
}

// Cancel stops the running call, here or in the engine.
func (h *Hub) Cancel() {
	h.mu.Lock()
	stop := h.cancel
	h.mu.Unlock()
	if stop != nil {
		stop()
	} else if h.Engine != nil {
		h.Engine.Cancel()
	}
}

type state struct {
	*Service
	Command string `json:"command"`
	On      bool   `json:"on"`
	// From names the variable the key came from.
	From string `json:"from,omitempty"`
}

func states() []state {
	out := []state{}
	for _, s := range Services {
		st := state{Service: s, Command: s.Name, On: keys(s) != nil}
		keysMu.Lock()
		if st.On && len(readKeys()[s.Name]) == 0 {
			st.From = s.env
		}
		keysMu.Unlock()
		out = append(out, st)
	}
	return out
}

func text(p map[string]any, name string) string {
	s, _ := p[name].(string)
	return strings.TrimSpace(s)
}

// Call has the shape of the engine's own, so both interfaces can use either.
func (h *Hub) Call(method string, params map[string]any, on func(engine.Event)) (json.RawMessage, error) {
	emit := func(event string, data any) {
		if b, err := json.Marshal(data); err == nil && on != nil {
			on(engine.Event{Name: event, Data: b})
		}
	}
	name := text(params, "name")
	switch method {
	case "plugin_run":
		if s := Find(text(params, "command")); s != nil {
			return h.do(func(ctx context.Context) (any, error) { return h.ask(ctx, s, text(params, "text"), emit) })
		}
	case "connect", "disconnect":
		s := Find(name)
		if s == nil {
			return nil, fmt.Errorf("there is no connector called %q", name)
		}
		return h.do(func(ctx context.Context) (any, error) {
			if method == "disconnect" {
				return map[string]any{"connectors": states()}, saveKeys(s, nil)
			}
			with := map[string]string{}
			fields, _ := params["fields"].(map[string]any)
			for _, f := range s.Fields {
				with[f.Name] = text(fields, f.Name)
			}
			err := h.Connect(ctx, s, with, func(t string) { emit("progress", t) })
			return map[string]any{"connectors": states()}, err
		})
	case "new":
		h.mu.Lock()
		h.said = map[string][]turn{}
		h.mu.Unlock()
	case "plugins", "plugin":
		raw, err := h.Engine.Call(method, params, on)
		if err != nil {
			return raw, err
		}
		var all map[string]any
		if err := json.Unmarshal(raw, &all); err != nil || all == nil {
			return raw, nil
		}
		all["connectors"] = states()
		return json.Marshal(all)
	}
	return h.Engine.Call(method, params, on)
}

// do runs one piece of work that Cancel can stop.
func (h *Hub) do(work func(context.Context) (any, error)) (json.RawMessage, error) {
	ctx, stop := context.WithCancel(context.Background())
	h.mu.Lock()
	h.cancel = stop
	h.mu.Unlock()
	defer func() {
		h.mu.Lock()
		h.cancel = nil
		h.mu.Unlock()
		stop()
	}()
	v, err := work(ctx)
	if ctx.Err() != nil {
		return nil, errors.New("stopped")
	}
	if err != nil {
		return nil, err
	}
	return json.Marshal(v)
}

// Connect checks what the user filled in and keeps it on this computer.
func (h *Hub) Connect(ctx context.Context, s *Service, with map[string]string, tell func(string)) error {
	for _, f := range s.Fields {
		if with[f.Name] = strings.TrimSpace(with[f.Name]); with[f.Name] == "" {
			return fmt.Errorf("fill in: %s", f.Label)
		}
		if strings.ContainsFunc(with[f.Name], func(r rune) bool { return r <= ' ' || r > '~' }) {
			return fmt.Errorf("%s has a character that does not belong there. Copy it again", f.Label)
		}
	}
	if err := s.connect(ctx, h, with, tell); err != nil {
		return err
	}
	return saveKeys(s, with)
}

func (h *Hub) ask(ctx context.Context, s *Service, t string, emit func(string, any)) (result, error) {
	if keys(s) == nil {
		return result{}, fmt.Errorf("%s is not connected yet. Connect it under Plugins in the app window, or with: fenvyr connect %s", s.Title, s.Name)
	}
	r, err := s.run(ctx, h, t, emit)
	if r.Sources == nil {
		r.Sources = []string{}
	}
	r.As = "ask"
	return r, err
}

/* ---------- Files named with an @ ---------- */

var (
	named  = regexp.MustCompile(`(?:^|\s)@([^\s@]+)`)
	secret = regexp.MustCompile(`(?i)(^|[/\\])(\.env[^/\\]*|\.npmrc|\.netrc|\.pypirc|id_[a-z0-9]+|credentials[^/\\]*|connect\.json|secrets?\.(ya?ml|json|toml|txt|env)|[^/\\]*\.(pem|key|p12|pfx|jks|keystore))$`)
)

const maxFile = 400 << 10

// attach adds the files that are named with an @ to the question.
func (h *Hub) attach(question string) (string, []string, error) {
	var files []string
	var more strings.Builder
	for _, m := range named.FindAllStringSubmatch(question, -1) {
		name := strings.ReplaceAll(strings.TrimRight(m[1], ".,:;!?)"), `\`, "/")
		if slices.Contains(files, name) {
			continue
		}
		if secret.MatchString(name) {
			return "", nil, fmt.Errorf("%s usually holds passwords or keys, so it is not sent", name)
		}
		b, err := h.read(name)
		if err != nil {
			return "", nil, fmt.Errorf("cannot send %s: %w", name, err)
		}
		files = append(files, name)
		fmt.Fprintf(&more, "\n\n<file path=%q>\n%s\n</file>", name, b)
	}
	return question + more.String(), files, nil
}

// read opens a text file of the project. OpenRoot refuses ways out of it.
func (h *Hub) read(name string) ([]byte, error) {
	d, err := os.OpenRoot(h.root)
	if err != nil {
		return nil, err
	}
	defer d.Close()
	f, err := d.Open(filepath.FromSlash(name))
	if err != nil {
		return nil, errors.New("there is no such file in this project")
	}
	defer f.Close()
	st, err := f.Stat()
	if err != nil || !st.Mode().IsRegular() {
		return nil, errors.New("it is not a file")
	}
	if st.Size() > maxFile {
		return nil, errors.New("it is larger than 400 KB")
	}
	b, err := io.ReadAll(f)
	if err == nil && !utf8.Valid(b) {
		err = errors.New("it is not a text file")
	}
	return b, err
}

// talk returns what was said to a service before, without the oldest parts.
func (h *Hub) talk(name string) []turn {
	h.mu.Lock()
	defer h.mu.Unlock()
	t := h.said[name]
	return slices.Clone(t[max(0, len(t)-20):])
}

func (h *Hub) remember(name, question, answer string) {
	h.mu.Lock()
	defer h.mu.Unlock()
	h.said[name] = append(h.said[name], turn{true, question}, turn{false, answer})
}

/* ---------- Requests ---------- */

var client = &http.Client{Transport: &http.Transport{Proxy: http.ProxyFromEnvironment, TLSHandshakeTimeout: 15 * time.Second, ResponseHeaderTimeout: 3 * time.Minute, ForceAttemptHTTP2: true}, CheckRedirect: func(r *http.Request, before []*http.Request) error {
	if len(before) >= 10 {
		return errors.New("it leads in circles")
	}
	// Go drops the usual header with a key on the way to another site, but not this one.
	if r.URL.Host != before[0].URL.Host {
		r.Header.Del("X-Figma-Token")
	}
	return nil
}}

// fetch sends one request and returns the open answer. Anything but a good
// answer becomes an error in plain words.
func fetch(ctx context.Context, title, method, url string, head map[string]string, body []byte) (*http.Response, error) {
	r, err := http.NewRequestWithContext(ctx, method, url, bytes.NewReader(body))
	if err != nil {
		return nil, err
	}
	for k, v := range head {
		r.Header.Set(k, v)
	}
	res, err := client.Do(r)
	if err != nil {
		return nil, unreachable(title, err)
	}
	if res.StatusCode/100 == 2 {
		return res, nil
	}
	defer res.Body.Close()
	b, _ := io.ReadAll(io.LimitReader(res.Body, 64<<10))
	return nil, refused(title, res.StatusCode, reason(b))
}

func unreachable(title string, err error) error {
	var inner interface{ Unwrap() error }
	if errors.As(err, &inner) && inner.Unwrap() != nil {
		err = inner.Unwrap() // without the address, which can be long
	}
	return fmt.Errorf("%s cannot be reached. Check your internet connection (%w)", title, err)
}

// reason finds the explanation in an error, wherever a service puts it.
func reason(b []byte) string {
	var v struct {
		Error            any    `json:"error"`
		ErrorDescription string `json:"error_description"`
		Err              string `json:"err"`
		Message          string `json:"message"`
	}
	_ = json.Unmarshal(b, &v)
	if m, ok := v.Error.(map[string]any); ok {
		if s, ok := m["message"].(string); ok {
			return s
		}
	}
	s, _ := v.Error.(string)
	for _, x := range []string{v.ErrorDescription, v.Message, v.Err, s} {
		if x != "" {
			return x
		}
	}
	return ""
}

func refused(title string, code int, why string) error {
	what := fmt.Sprintf("%s answered with error %d", title, code)
	switch {
	case code == 401:
		what = title + " did not accept the key. Connect it again with a new one"
	case code == 403:
		what = title + " does not allow this with your key"
	case code == 404:
		what = title + " cannot find it, or your key may not see it"
	case code == 429:
		what = title + " wants you to wait, or your account has no credit left"
	case code >= 500:
		what = title + " has a problem right now. Try again later"
	}
	if why = strings.TrimSpace(why); why != "" {
		if len(why) > 400 {
			why = strings.ToValidUTF8(why[:400], "") + "..."
		}
		what += ": " + why
	}
	return errors.New(what)
}

func getJSON(ctx context.Context, title, url string, head map[string]string, out any) error {
	res, err := fetch(ctx, title, http.MethodGet, url, head, nil)
	if err != nil {
		return err
	}
	return decode(title, res, out)
}

func decode(title string, res *http.Response, out any) error {
	defer res.Body.Close()
	if err := json.NewDecoder(io.LimitReader(res.Body, 80<<20)).Decode(out); err != nil {
		return fmt.Errorf("%s sent something that cannot be read: %w", title, err)
	}
	return nil
}

// keep downloads a picture or film into the gallery.
func keep(ctx context.Context, title, url, name string) (string, string, error) {
	if !strings.HasPrefix(url, "https://") && !strings.HasPrefix(url, testing_) {
		return "", "", fmt.Errorf("%s gave an address that is not safe to open", title)
	}
	res, err := fetch(ctx, title, http.MethodGet, url, nil, nil)
	if err != nil {
		return "", "", err
	}
	defer res.Body.Close()
	const most = 500 << 20
	b, err := io.ReadAll(io.LimitReader(res.Body, most+1))
	if err != nil || len(b) > most {
		return "", "", fmt.Errorf("the file from %s could not be downloaded", title)
	}
	ext := map[string]string{"image/png": ".png", "image/jpeg": ".jpg", "video/mp4": ".mp4"}[http.DetectContentType(b)]
	if ext == "" {
		return "", "", fmt.Errorf("%s did not send a picture or a video", title)
	}
	file := name + "-" + time.Now().Format("20060102-150405") + ext
	if err := os.MkdirAll(home.Gallery(), 0o755); err != nil {
		return "", "", err
	}
	path := filepath.Join(home.Gallery(), file)
	return file, path, os.WriteFile(path, b, 0o644)
}

// testing_ is an address that tests may use without https. It is never set in
// the program itself, and "-" cannot start an address.
var testing_ = "-"
