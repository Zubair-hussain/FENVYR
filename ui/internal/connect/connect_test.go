package connect

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/http"
	"net/http/httptest"
	"net/url"
	"os"
	"path/filepath"
	"runtime"
	"strings"
	"testing"
	"time"

	"github.com/anthropics/anthropic-sdk-go/v2/option"

	"github.com/Zubair-hussain/fenvyr/ui/internal/engine"
)

type fake struct{ called, cancelled int }

func (f *fake) Call(string, map[string]any, func(engine.Event)) (json.RawMessage, error) {
	f.called++
	return json.RawMessage(`{"plugins":[]}`), nil
}
func (f *fake) Cancel() { f.cancelled++ }

const picture = "\x89PNG\r\n\x1a\nrest"

// services starts one server that plays all of them, and a home without keys.
func services(t *testing.T, answer map[string]http.HandlerFunc) (*Hub, *fake, string) {
	t.Helper()
	mux := http.NewServeMux()
	for at, f := range answer {
		mux.HandleFunc(at, f)
	}
	srv := httptest.NewServer(mux)
	root := t.TempDir()
	t.Setenv("FENVYR_HOME", t.TempDir())
	t.Setenv("FENVYR_GALLERY", t.TempDir())
	for _, v := range []string{"ANTHROPIC_API_KEY", "OPENAI_API_KEY", "FIGMA_TOKEN", "GITHUB_TOKEN", "GITLAB_TOKEN", "NOTION_TOKEN", "SLACK_TOKEN"} {
		t.Setenv(v, "")
	}
	for name, at := range map[string]*string{"github": &githubAPI, "gitlab": &gitlabAPI, "notion": &notionAPI, "slack": &slackAPI} {
		old := *at
		*at = srv.URL + "/" + name
		t.Cleanup(func() { *at = old })
	}
	oldOpenAI, oldFigma, oldCanva, oldPoll := openaiAPI, figmaAPI, canvaAPI, canvaPoll
	openaiAPI, figmaAPI, canvaAPI, canvaPoll, testing_ = srv.URL+"/openai", srv.URL+"/figma", srv.URL+"/canva", time.Millisecond, srv.URL
	claudeOptions = []option.RequestOption{option.WithBaseURL(srv.URL + "/claude/"), option.WithMaxRetries(0)}
	t.Cleanup(func() {
		srv.Close()
		openaiAPI, figmaAPI, canvaAPI, canvaPoll, testing_, claudeOptions = oldOpenAI, oldFigma, oldCanva, oldPoll, "-", nil
	})
	f := &fake{}
	return Wrap(f, root, func(string) { t.Error("a page was opened") }), f, root
}

func say(text string) http.HandlerFunc {
	return func(w http.ResponseWriter, _ *http.Request) {
		w.Header().Set("Content-Type", "application/json")
		_, _ = io.WriteString(w, text)
	}
}

func refuse(code int, text string) http.HandlerFunc {
	return func(w http.ResponseWriter, _ *http.Request) {
		w.Header().Set("Content-Type", "application/json")
		w.WriteHeader(code)
		_, _ = io.WriteString(w, text)
	}
}

func run(h *Hub, command, text string) (result, string, error) {
	var r result
	var streamed string
	raw, err := h.Call("plugin_run", map[string]any{"command": command, "text": text}, func(e engine.Event) {
		if e.Name == "token" {
			var s string
			_ = json.Unmarshal(e.Data, &s)
			streamed += s
		}
	})
	_ = json.Unmarshal(raw, &r)
	return r, streamed, err
}

func join(h *Hub, name string, fields map[string]any) error {
	_, err := h.Call("connect", map[string]any{"name": name, "fields": fields}, nil)
	return err
}

func TestNothingIsUsedBeforeItIsConnected(t *testing.T) {
	h, f, _ := services(t, nil)
	for _, s := range Services {
		if _, _, err := run(h, s.Name, "hello"); err == nil || !strings.Contains(err.Error(), "fenvyr connect "+s.Name) {
			t.Errorf("%s: %v", s.Name, err)
		}
	}
	if f.called != 0 {
		t.Error("the engine was asked")
	}
	if _, _, err := run(h, "review", "x"); err != nil || f.called != 1 {
		t.Error("another plugin did not reach the engine", err)
	}
}

func TestAKeyIsCheckedKeptAndNeverShown(t *testing.T) {
	h, _, _ := services(t, map[string]http.HandlerFunc{"GET /openai/models": func(w http.ResponseWriter, r *http.Request) {
		if r.Header.Get("Authorization") != "Bearer good-key" {
			refuse(401, `{"error":{"message":"Incorrect API key"}}`)(w, r)
			return
		}
		say(`{"data":[]}`)(w, r)
	}})
	for _, bad := range []string{"", "two words", "wrong"} {
		if err := join(h, "openai", map[string]any{"key": bad}); err == nil {
			t.Errorf("%q was accepted", bad)
		}
	}
	if _, err := os.Stat(keysFile()); err == nil {
		t.Error("a bad key was kept")
	}
	if err := join(h, "openai", map[string]any{"key": " good-key\n"}); err != nil {
		t.Fatal(err)
	}
	raw, err := h.Call("plugins", nil, nil)
	if err != nil || strings.Contains(string(raw), "good-key") {
		t.Error("the key was shown", err)
	}
	var got struct {
		Connectors []struct {
			Name string
			On   bool
		}
	}
	_ = json.Unmarshal(raw, &got)
	if len(got.Connectors) != len(Services) || got.Connectors[1].Name != "openai" || !got.Connectors[1].On || got.Connectors[0].On {
		t.Errorf("%+v", got)
	}
	if st, err := os.Stat(keysFile()); err != nil || runtime.GOOS != "windows" && st.Mode().Perm() != 0o600 {
		t.Error("others can read the keys", err)
	}
	if _, err := h.Call("disconnect", map[string]any{"name": "openai"}, nil); err != nil || keys(openai) != nil {
		t.Error("it is still connected", err)
	}
	if b, _ := os.ReadFile(keysFile()); strings.Contains(string(b), "good-key") {
		t.Error("the key is still on disk")
	}
	t.Setenv("OPENAI_API_KEY", "from-outside")
	if s := states()[1]; !s.On || s.From != "OPENAI_API_KEY" {
		t.Errorf("the variable was not used: %+v", s)
	}
}

// sent keeps what a service received.
func sent(body *string, then http.HandlerFunc) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		b, _ := io.ReadAll(r.Body)
		*body = string(b)
		then(w, r)
	}
}

func events(list ...string) http.HandlerFunc {
	return func(w http.ResponseWriter, _ *http.Request) {
		w.Header().Set("Content-Type", "text/event-stream")
		for _, e := range list {
			var v struct{ Type string }
			_ = json.Unmarshal([]byte(e), &v)
			fmt.Fprintf(w, "event: %s\ndata: %s\n\n", v.Type, e)
		}
	}
}

func TestOnlyNamedFilesAreSentToOpenAI(t *testing.T) {
	var body string
	h, _, root := services(t, map[string]http.HandlerFunc{"POST /openai/responses": sent(&body, events(
		`{"type":"response.created","response":{"model":"gpt-test"}}`,
		`{"type":"response.output_text.delta","delta":"It "}`, `{"type":"response.output_text.delta","delta":"adds."}`,
		`{"type":"response.completed","response":{"model":"gpt-test"}}`))})
	t.Setenv("OPENAI_API_KEY", "k")
	_ = os.WriteFile(filepath.Join(root, "sum.go"), []byte("func sum()"), 0o644)
	_ = os.WriteFile(filepath.Join(root, "other.go"), []byte("func other()"), 0o644)
	r, streamed, err := run(h, "openai", "What does @sum.go do?")
	if err != nil || r.Answer != "It adds." || streamed != r.Answer || len(r.Sources) != 1 || r.Usage["model"] != "gpt-test, online" {
		t.Fatalf("%+v %q %v", r, streamed, err)
	}
	if !strings.Contains(body, "func sum()") || strings.Contains(body, "func other()") || !strings.Contains(body, `"store":false`) {
		t.Error(body)
	}
	if _, _, err = run(h, "openai", "And now?"); err != nil || !strings.Contains(body, "It adds.") {
		t.Error("the conversation was forgotten", err)
	}
	_, _ = h.Call("new", nil, nil)
	if _, _, err = run(h, "openai", "And now?"); err != nil || strings.Contains(body, "It adds.") {
		t.Error("a new chat still holds the old one", err)
	}
}

func TestFilesWithKeysAndFilesOutsideAreNeverSent(t *testing.T) {
	h, _, root := services(t, map[string]http.HandlerFunc{"/": func(http.ResponseWriter, *http.Request) { t.Error("something was sent") }})
	t.Setenv("OPENAI_API_KEY", "k")
	t.Setenv("ANTHROPIC_API_KEY", "k")
	_ = os.WriteFile(filepath.Join(filepath.Dir(root), "outside.txt"), []byte("private"), 0o644)
	for name, data := range map[string]string{".env": "A=1", ".env.local": "A=1", "server.pem": "x", "secrets.yml": "x", "app.bin": "\xff\xfe\x00", "large.txt": strings.Repeat("x", maxFile+1)} {
		_ = os.WriteFile(filepath.Join(root, name), []byte(data), 0o644)
	}
	for _, name := range []string{".env", ".ENV", ".env.local", "server.pem", "secrets.yml", "app.bin", "large.txt", "missing.txt", "../outside.txt", "config/../../outside.txt"} {
		for _, s := range []string{"openai", "claude"} {
			if _, _, err := run(h, s, "read @"+name); err == nil {
				t.Errorf("%s was sent to %s", name, s)
			}
		}
	}
}

func TestAnInterruptedOrRefusedAnswerIsAnError(t *testing.T) {
	for what, f := range map[string]http.HandlerFunc{
		"was interrupted":    events(`{"type":"response.output_text.delta","delta":"half"}`),
		"too busy":           events(`{"type":"response.failed","response":{"error":{"message":"too busy"}}}`),
		"declined":           events(`{"type":"response.refusal.delta","delta":"no"}`, `{"type":"response.completed"}`),
		"no credit left":     refuse(429, `{"error":{"message":"quota"}}`),
		"did not accept the": refuse(401, `{}`),
	} {
		t.Run(what, func(t *testing.T) {
			h, _, _ := services(t, map[string]http.HandlerFunc{"POST /openai/responses": f})
			t.Setenv("OPENAI_API_KEY", "k")
			if _, _, err := run(h, "openai", "hello"); err == nil || !strings.Contains(err.Error(), what) {
				t.Error(err)
			}
		})
	}
}

func claudeEvents(text, why string) http.HandlerFunc {
	return events(
		`{"type":"message_start","message":{"id":"m","type":"message","role":"assistant","model":"claude-test","content":[],"stop_reason":null,"stop_sequence":null,"usage":{"input_tokens":1,"output_tokens":1}}}`,
		`{"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}`,
		`{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"`+text+`"}}`,
		`{"type":"content_block_stop","index":0}`,
		`{"type":"message_delta","delta":{"stop_reason":"`+why+`","stop_sequence":null},"usage":{"output_tokens":5}}`,
		`{"type":"message_stop"}`)
}

func TestClaudeAnswers(t *testing.T) {
	var body string
	h, _, _ := services(t, map[string]http.HandlerFunc{
		"GET /claude/v1/models": func(w http.ResponseWriter, r *http.Request) {
			if r.Header.Get("Authorization") != "Bearer good" {
				refuse(401, `{"type":"error","error":{"type":"authentication_error","message":"invalid key"}}`)(w, r)
				return
			}
			say(`{"data":[],"has_more":false}`)(w, r)
		},
		"POST /claude/v1/messages": sent(&body, claudeEvents("Hello.", "end_turn")),
	})
	if err := join(h, "claude", map[string]any{"key": "bad"}); err == nil || !strings.Contains(err.Error(), "did not accept the key") {
		t.Error(err)
	}
	if err := join(h, "claude", map[string]any{"key": "good"}); err != nil {
		t.Fatal(err)
	}
	r, streamed, err := run(h, "claude", "hi")
	if err != nil || r.Answer != "Hello." || streamed != "Hello." || r.Usage["model"] != "claude-test, online" {
		t.Fatalf("%+v %q %v", r, streamed, err)
	}
	if !strings.Contains(body, `"claude-opus-5-6"`) || !strings.Contains(body, `"stream":true`) {
		t.Error(body)
	}
	if _, _, err := run(h, "claude", "more"); err != nil || !strings.Contains(body, "Hello.") {
		t.Error("the conversation was forgotten", err)
	}
}

func TestClaudeMayDecline(t *testing.T) {
	h, _, _ := services(t, map[string]http.HandlerFunc{"POST /claude/v1/messages": claudeEvents("", "refusal")})
	t.Setenv("ANTHROPIC_API_KEY", "k")
	if _, _, err := run(h, "claude", "hi"); err == nil || !strings.Contains(err.Error(), "declined") {
		t.Error(err)
	}
}

func TestStopEndsARequest(t *testing.T) {
	began := make(chan bool)
	h, f, _ := services(t, map[string]http.HandlerFunc{"POST /openai/responses": func(_ http.ResponseWriter, r *http.Request) {
		_, _ = io.ReadAll(r.Body)
		close(began)
		<-r.Context().Done()
	}})
	t.Setenv("OPENAI_API_KEY", "k")
	go func() { <-began; h.Cancel() }()
	if _, _, err := run(h, "openai", "hello"); err == nil || err.Error() != "stopped" {
		t.Error(err)
	}
	if h.Cancel(); f.cancelled != 1 {
		t.Error("the engine was not stopped when nothing ran here")
	}
}

func TestFigmaDescribesAFrame(t *testing.T) {
	var at string
	h, _, _ := services(t, map[string]http.HandlerFunc{
		"GET /figma/files/{key}": func(w http.ResponseWriter, r *http.Request) {
			switch {
			case r.Header.Get("X-Figma-Token") != "good":
				refuse(403, `{"status":403,"err":"Invalid token"}`)(w, r)
			case r.PathValue("key") == "fenvyr":
				refuse(404, `{"status":404,"err":"Not found"}`)(w, r)
			default:
				say(`{"name":"Shop","document":{"children":[{"name":"Page 1","children":[{"name":"Home","absoluteBoundingBox":{"width":390,"height":844}}]}]}}`)(w, r)
			}
		},
		"GET /figma/files/Abc123/nodes": say(`{"name":"Shop","nodes":{"1:2":{"document":{"name":"Home","type":"FRAME","layoutMode":"VERTICAL","itemSpacing":16,"absoluteBoundingBox":{"width":390,"height":844},"fills":[{"type":"SOLID","color":{"r":1,"g":0.5,"b":0}}],"children":[
			{"name":"Title","type":"TEXT","characters":"Buy bread","style":{"fontFamily":"Inter","fontWeight":600,"fontSize":24}},{"name":"Hidden","type":"TEXT","visible":false,"characters":"Hidden words"}]}}}}`),
		"GET /figma/images/Abc123": func(w http.ResponseWriter, r *http.Request) { say(`{"images":{"1:2":"`+at+`/frame.png"}}`)(w, r) },
		"GET /frame.png":           say(picture),
	})
	at = testing_
	if err := join(h, "figma", map[string]any{"key": "bad"}); err == nil {
		t.Error("a bad token was accepted")
	}
	if err := join(h, "figma", map[string]any{"key": "good"}); err != nil {
		t.Fatal(err)
	}
	r, _, err := run(h, "figma", "https://www.figma.com/design/Abc123/Shop?node-id=1-2&t=x")
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{"#ff8000", "Inter 600, 24 px", "Buy bread", "vertical with gap 16", "390 x 844"} {
		if !strings.Contains(r.Answer, want) {
			t.Errorf("%q is missing in %s", want, r.Answer)
		}
	}
	if b, _ := os.ReadFile(r.File); strings.Contains(r.Answer, "Hidden words") || string(b) != picture || r.Name != filepath.Base(r.File) {
		t.Errorf("%+v", r)
	}
	if r, _, err = run(h, "figma", "https://figma.com/file/Abc123/Shop"); err != nil || !strings.Contains(r.Answer, "Home, 390 x 844") {
		t.Error(r.Answer, err)
	}
	for _, bad := range []string{"", "hello", "https://evil.example/design/Abc123", "https://www.figma.com/design/Abc123?node-id=1%2F2"} {
		if _, _, err := run(h, "figma", bad); err == nil {
			t.Errorf("%q was accepted", bad)
		}
	}
}

func TestCanvaSignsInRenewsAndSaves(t *testing.T) {
	var forms []url.Values
	var at string
	token := func(w http.ResponseWriter, r *http.Request) {
		_ = r.ParseForm()
		forms = append(forms, r.PostForm)
		if id, pass, _ := r.BasicAuth(); id != "me" || pass != "shh" {
			refuse(401, `{}`)(w, r)
			return
		}
		say(fmt.Sprintf(`{"access_token":"a%d","refresh_token":"r%d","expires_in":14400}`, len(forms), len(forms)))(w, r)
	}
	asked := 0
	h, _, _ := services(t, map[string]http.HandlerFunc{
		"POST /canva/oauth/token": token,
		"GET /canva/designs": func(w http.ResponseWriter, r *http.Request) {
			if r.Header.Get("Authorization") != fmt.Sprintf("Bearer a%d", len(forms)) {
				t.Error("an old token was used:", r.Header.Get("Authorization"))
			}
			say(`{"items":[{"id":"DAFabc123","title":"Poster","updated_at":1700000000}]}`)(w, r)
		},
		"POST /canva/exports": say(`{"job":{"id":"j1","status":"in_progress"}}`),
		"GET /canva/exports/j1": func(w http.ResponseWriter, r *http.Request) {
			if asked++; asked < 3 {
				say(`{"job":{"id":"j1","status":"in_progress"}}`)(w, r)
				return
			}
			say(`{"job":{"id":"j1","status":"success","urls":["`+at+`/poster.png"]}}`)(w, r)
		},
		"GET /poster.png": say(picture),
	})
	at = testing_
	old := canvaPort
	canvaPort = "39417"
	defer func() { canvaPort = old }()
	// The user's browser: first somebody else's answer, then the real one.
	h.open = func(page string) {
		go func() {
			u, _ := url.Parse(page)
			q := u.Query()
			for state, want := range map[string]int{"forged": 403} {
				if res, err := http.Get(q.Get("redirect_uri") + "?code=evil&state=" + state); err != nil || res.StatusCode != want {
					t.Error("a forged answer was accepted", err)
				}
			}
			if q.Get("code_challenge_method") != "S256" || q.Get("code_challenge") == "" {
				t.Error("no proof was sent along")
			}
			_, _ = http.Get(q.Get("redirect_uri") + "?code=real&state=" + url.QueryEscape(q.Get("state")))
		}()
	}
	if err := join(h, "canva", map[string]any{"id": "me", "secret": "shh"}); err != nil {
		t.Fatal(err)
	}
	if len(forms) != 1 || forms[0].Get("code") != "real" || len(forms[0].Get("code_verifier")) < 43 {
		t.Fatalf("%v", forms)
	}
	if r, _, err := run(h, "canva", "poster"); err != nil || !strings.Contains(r.Answer, "DAFabc123") || len(forms) != 1 {
		t.Error(r, err)
	}
	// Two minutes before it ends, the access is renewed, and the new key is kept.
	k := keys(canva)
	k["until"] = "1"
	_ = saveKeys(canva, k)
	if _, _, err := run(h, "canva", ""); err != nil || len(forms) != 2 || forms[1].Get("refresh_token") != "r1" || keys(canva)["refresh"] != "r2" {
		t.Error(forms, err)
	}
	r, _, err := run(h, "canva", "save https://www.canva.com/design/DAFabc123/edit")
	if b, _ := os.ReadFile(r.File); err != nil || string(b) != picture {
		t.Error(r, err)
	}
	if _, _, err := run(h, "canva", "save ../../x"); err == nil {
		t.Error("a wrong ID was accepted")
	}
}

func TestOnlySafePicturesAreKept(t *testing.T) {
	services(t, map[string]http.HandlerFunc{"GET /page": say("<html>")})
	if _, _, err := keep(context.Background(), "Figma", testing_+"/page", "x"); err == nil {
		t.Error("a page was kept as a picture")
	}
	if _, _, err := keep(context.Background(), "Figma", "http://example.com/x.png", "x"); err == nil {
		t.Error("a picture came over an open connection")
	}
}

func TestLongErrorsAndLostConnectionsAreReadable(t *testing.T) {
	if got := refused("Canva", 500, strings.Repeat("é", 400)).Error(); len(got) > 520 || !strings.HasSuffix(got, "...") {
		t.Error(got)
	}
	err := unreachable("Canva", &url.Error{Op: "Get", URL: "https://x/?secret=1", Err: errors.New("no route")})
	if strings.Contains(err.Error(), "secret") || !strings.Contains(err.Error(), "no route") {
		t.Error(err)
	}
}
