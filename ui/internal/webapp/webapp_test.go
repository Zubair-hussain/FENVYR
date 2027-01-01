package webapp

import (
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"net/http"
	"net/http/httptest"
	"net/url"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"
	"time"

	"github.com/Zubair-hussain/fenvyr/ui/internal/engine"
)

type fake struct{ called string }

func (f *fake) Call(m string, _ map[string]any, on func(engine.Event)) (json.RawMessage, error) {
	f.called = m
	on(engine.Event{Name: "progress", Data: json.RawMessage(`"reading"`)})
	return json.RawMessage(`{"ok":true}`), nil
}
func (f *fake) Cancel() {}

func app(f *fake) *App { return &App{engine: f, root: "."} }

// sign does what the page does, with a new nonce each time.
var count int

func sign(r *http.Request, key, body string, age time.Duration) {
	count++
	at, nonce, sum := strconv.FormatInt(time.Now().Add(-age).UnixMilli(), 10), fmt.Sprintf("%032d", count), sha256.Sum256([]byte(body))
	b := hex.EncodeToString(sum[:])
	r.Header.Set(signHeader, strings.Join([]string{at, nonce, b, hex.EncodeToString(newGuard(key).code(r.Method, r.URL.RequestURI(), at, nonce, b))}, "."))
}

func post(f *fake, host, key, body string) *httptest.ResponseRecorder {
	r := httptest.NewRequest(http.MethodPost, "/api/call", strings.NewReader(body))
	r.Host = host
	sign(r, key, body, 0)
	w := httptest.NewRecorder()
	Handler(app(f), "127.0.0.1:9", "secret").ServeHTTP(w, r)
	return w
}

func TestOnlyThePageWithTheKeyGetsIn(t *testing.T) {
	for _, c := range []struct {
		host, key, body string
		code            int
	}{
		{"127.0.0.1:9", "secret", `{"method":"errors"}`, 200},
		{"127.0.0.1:9", "wrong", `{"method":"errors"}`, 403},
		{"127.0.0.1:9", "", `{"method":"errors"}`, 403},
		{"evil.example", "secret", `{"method":"errors"}`, 403},
		{"127.0.0.1:9", "secret", `{"method":"serve"}`, 400},
		{"127.0.0.1:9", "secret", `nonsense`, 400},
		{"127.0.0.1:9", "secret", `{"method":"plugin","params":{"text":"off review"}}`, 200},
		{"127.0.0.1:9", "secret", `{"method":"plugin","params":{"text":"add C:/x"}}`, 400},
	} {
		f := &fake{}
		w := post(f, c.host, c.key, c.body)
		if w.Code != c.code || (f.called != "") != (c.code == 200) {
			t.Errorf("%+v: got %d, called %q", c, w.Code, f.called)
		}
	}
}

func TestACodeWorksOnceAndOnlyForItsOwnRequest(t *testing.T) {
	const body = `{"method":"errors"}`
	h := Handler(app(&fake{}), "127.0.0.1:9", "secret")
	send := func(method, path, body, code string) int {
		r := httptest.NewRequest(method, path, strings.NewReader(body))
		r.Host = "127.0.0.1:9"
		r.Header.Set(signHeader, code)
		w := httptest.NewRecorder()
		h.ServeHTTP(w, r)
		return w.Code
	}
	code := func(age time.Duration) string {
		r := httptest.NewRequest("POST", "/api/call", nil)
		sign(r, "secret", body, age)
		return r.Header.Get(signHeader)
	}
	c := code(0)
	if send("POST", "/api/cancel", body, c) != 403 || send("POST", "/api/call?x=1", body, c) != 403 {
		t.Error("a code worked for another address")
	}
	if send("POST", "/api/call", body, c) != 200 {
		t.Error("a good request was refused")
	}
	if send("POST", "/api/call", body, c) != 403 {
		t.Error("a code worked twice")
	}
	if send("POST", "/api/call", `{"method":"fix"}`, code(0)) != 403 {
		t.Error("a changed request was accepted")
	}
	if send("POST", "/api/call", body, code(2*time.Minute)) != 403 || send("POST", "/api/call", body, code(-2*time.Minute)) != 403 {
		t.Error("a code from another time was accepted")
	}
	for _, bad := range []string{"", "...", "secret", c + ".", strings.Replace(c, ".", ".x", 1)} {
		if send("POST", "/api/call", body, bad) != 403 {
			t.Errorf("%q was accepted", bad)
		}
	}
}

func TestProgressThenResult(t *testing.T) {
	got := strings.Split(strings.TrimSpace(post(&fake{}, "127.0.0.1:9", "secret", `{"method":"index"}`).Body.String()), "\n")
	if len(got) != 2 || !strings.Contains(got[0], "reading") || !strings.Contains(got[1], `"result"`) {
		t.Errorf("got %q", got)
	}
}

func TestOnlyFilesFromTheGalleryAreServed(t *testing.T) {
	dir := t.TempDir()
	t.Setenv("FENVYR_GALLERY", filepath.Join(dir, "gallery"))
	_ = os.Mkdir(filepath.Join(dir, "gallery"), 0o755)
	_ = os.WriteFile(filepath.Join(dir, "gallery", "fox.png"), []byte("fox"), 0o644)
	_ = os.WriteFile(filepath.Join(dir, "gallery", "notes.txt"), []byte("private"), 0o644)
	_ = os.WriteFile(filepath.Join(dir, "secret.png"), []byte("private"), 0o644)
	for _, c := range []struct {
		name, key string
		code      int
	}{{"fox.png", "secret", 200}, {"fox.png", "wrong", 403}, {"../secret.png", "secret", 400}, {`..\secret.png`, "secret", 400}, {"notes.txt", "secret", 400}, {"gone.png", "secret", 404}} {
		r := httptest.NewRequest(http.MethodGet, "/api/media?name="+url.QueryEscape(c.name), nil)
		r.Host = "127.0.0.1:9"
		sign(r, c.key, "", 0)
		w := httptest.NewRecorder()
		Handler(app(&fake{}), "127.0.0.1:9", "secret").ServeHTTP(w, r)
		if w.Code != c.code || strings.Contains(w.Body.String(), "private") {
			t.Errorf("%+v: got %d %q", c, w.Code, w.Body)
		}
	}
}

func ask(a *App, method, path, body string) *httptest.ResponseRecorder {
	r := httptest.NewRequest(method, path, strings.NewReader(body))
	r.Host = "127.0.0.1:9"
	sign(r, "secret", body, 0)
	w := httptest.NewRecorder()
	Handler(a, "127.0.0.1:9", "secret").ServeHTTP(w, r)
	return w
}

func TestChatsAreKept(t *testing.T) {
	t.Setenv("FENVYR_HOME", t.TempDir())
	a := app(&fake{})
	if w := ask(a, "PUT", "/api/chat/abcdef123456", `{"title":"Fox","project":"p","items":[{"text":"hi"}]}`); w.Code != 204 {
		t.Fatal(w.Code, w.Body)
	}
	if w := ask(a, "GET", "/api/home", ""); !strings.Contains(w.Body.String(), `"title":"Fox"`) {
		t.Error("the chat is not listed", w.Body)
	}
	if w := ask(a, "GET", "/api/chat/abcdef123456", ""); !strings.Contains(w.Body.String(), `"text":"hi"`) {
		t.Error("the chat came back without its messages", w.Body)
	}
	ask(a, "DELETE", "/api/chat/abcdef123456", "")
	if w := ask(a, "GET", "/api/chat/abcdef123456", ""); w.Code != 404 {
		t.Error("the chat was not deleted")
	}
	for _, id := range []string{"..%2f..%2fx", "short", "ABCDEF123456"} {
		if w := ask(a, "PUT", "/api/chat/"+id, `{}`); w.Code == 204 {
			t.Errorf("%s was accepted as a chat name", id)
		}
	}
}

func TestFilesOutsideTheProjectAreRefused(t *testing.T) {
	dir := t.TempDir()
	_ = os.MkdirAll(filepath.Join(dir, "shop", "src"), 0o755)
	_ = os.WriteFile(filepath.Join(dir, "shop", "src", "a.go"), []byte("package a"), 0o644)
	_ = os.WriteFile(filepath.Join(dir, "secret.txt"), []byte("private"), 0o644)
	a := &App{engine: &fake{}, root: filepath.Join(dir, "shop")}
	if w := ask(a, "GET", "/api/file?path=src/a.go", ""); w.Body.String() != "package a" {
		t.Error("the file was not shown", w.Code, w.Body)
	}
	for _, p := range []string{"../secret.txt", "src/../../secret.txt", filepath.Join(dir, "secret.txt"), "src"} {
		if w := ask(a, "GET", "/api/file?path="+url.QueryEscape(p), ""); w.Code == 200 {
			t.Errorf("%s was shown", p)
		}
	}
}

func TestAnotherProjectCanBeOpened(t *testing.T) {
	t.Setenv("FENVYR_HOME", t.TempDir())
	dir, next := t.TempDir(), &fake{}
	a := New(&fake{}, ".", func(string) (Engine, error) { return next, nil })
	b, _ := json.Marshal(map[string]string{"path": dir})
	if w := ask(a, "POST", "/api/open", string(b)); w.Code != 204 {
		t.Fatal(w.Code, w.Body)
	}
	if e, root := a.now(); e != next || root != dir {
		t.Error("the project did not change")
	}
	for _, p := range []string{"shop", filepath.Join(dir, "missing")} {
		b, _ := json.Marshal(map[string]string{"path": p})
		if w := ask(a, "POST", "/api/open", string(b)); w.Code == 204 {
			t.Errorf("%s was opened", p)
		}
	}
}

func TestOnlyPicturesCanBeAdded(t *testing.T) {
	t.Setenv("FENVYR_GALLERY", t.TempDir())
	a := app(&fake{})
	if w := ask(a, "POST", "/api/upload", "\x89PNG\r\n\x1a\nrest"); w.Code != 200 || !strings.Contains(w.Body.String(), ".png") {
		t.Error(w.Code, w.Body)
	}
	if w := ask(a, "POST", "/api/upload", "<script>"); w.Code != 400 {
		t.Error("a file that is not a picture was accepted")
	}
}

func TestBrowserNeedsTheKeyAndOpensOnlyWebPages(t *testing.T) {
	for key, want := range map[string]int{"wrong": 403, "secret": 400} {
		r := httptest.NewRequest("POST", "/api/browser", strings.NewReader(`{"do":"open","url":"file:///etc/passwd"}`))
		r.Host = "127.0.0.1:9"
		sign(r, key, `{"do":"open","url":"file:///etc/passwd"}`, 0)
		w := httptest.NewRecorder()
		Handler(app(&fake{}), "127.0.0.1:9", "secret").ServeHTTP(w, r)
		if w.Code != want {
			t.Errorf("%s: got %d %q", key, w.Code, w.Body)
		}
	}
}
