package webapp

import (
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"net/url"
	"os"
	"path/filepath"
	"strings"
	"testing"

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

func post(f *fake, host, key, body string) *httptest.ResponseRecorder {
	r := httptest.NewRequest(http.MethodPost, "/api/call", strings.NewReader(body))
	r.Host = host
	r.Header.Set("X-Fenvyr-Key", key)
	w := httptest.NewRecorder()
	Handler(app(f), "127.0.0.1:9", "secret").ServeHTTP(w, r)
	return w
}

