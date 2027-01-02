// Package webapp serves the app window: a page on this computer only.
package webapp

import (
	"context"
	"crypto/rand"
	"embed"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net"
	"net/http"
	"os"
	"path/filepath"
	"strings"
	"sync"
	"time"
	"unicode/utf8"

	"github.com/Zubair-hussain/fenvyr/ui/internal/browser"
	"github.com/Zubair-hussain/fenvyr/ui/internal/engine"
	"github.com/Zubair-hussain/fenvyr/ui/internal/update"
)

//go:embed index.html app.css app.js
var files embed.FS

// Engine is the part of the engine client this package needs.
type Engine interface {
	Call(method string, params map[string]any, onEvent func(engine.Event)) (json.RawMessage, error)
	Cancel()
}

// App is one window. It works in one project at a time.
type App struct {
	mu     sync.Mutex
	engine Engine
	root   string
	// start runs an engine for another folder.
	start func(root string) (Engine, error)
	// web is the browser in the side panel. It starts when first used.
	web browser.Browser
	// updates looks for new versions, and again says that one was installed.
	updates update.Updater
	again   chan struct{}
	// resumed is true when an update started this program for an open page.
	resumed bool
}

func New(e Engine, root string, start func(string) (Engine, error)) *App {
	remember(root)
	return &App{engine: e, root: root, start: start, web: browser.Browser{Profile: filepath.Join(dataDir(), "browser")}, again: make(chan struct{}, 1)}
}

func (a *App) now() (Engine, string) {
	a.mu.Lock()
	defer a.mu.Unlock()
	return a.engine, a.root
}

// Root is the folder of the project that is open.
func (a *App) Root() string { _, root := a.now(); return root }

// Close ends the engine that is running.
func (a *App) Close() {
	a.web.Close()
	e, _ := a.now()
	if c, ok := e.(interface{ Close() }); ok {
		c.Close()
	}
}

func (a *App) open(root string) error {
	root = strings.Trim(strings.TrimSpace(root), `"`)
	if !filepath.IsAbs(root) {
		return errors.New(`write the full path of the folder, such as C:\code\shop`)
	}
	root = filepath.Clean(root)
	if st, err := os.Stat(root); err != nil || !st.IsDir() {
		return fmt.Errorf("there is no folder at %s", root)
	}
	e, err := a.start(root)
	if err != nil {
		return err
	}
	a.mu.Lock()
	old := a.engine
	a.engine, a.root = e, root
	a.mu.Unlock()
	old.Cancel()
	if c, ok := old.(interface{ Close() }); ok {
		c.Close()
	}
	remember(root)
	return nil
}

// methods lists what the page may call. Adding documents or plugins by path is
// left to the terminal, where the user names the folder directly.
var methods = map[string]bool{"status": true, "index": true, "search": true, "find": true, "symbol": true, "errors": true, "fix": true, "undo": true, "explain": true, "ask": true, "talk": true, "chat": true, "new": true, "image": true, "edit": true, "video": true, "plugins": true, "plugin": true, "plugin_run": true, "skills": true, "docs": true, "models": true, "watchdog": true, "cloud": true, "trust": true, "untrust": true, "connect": true, "disconnect": true}

func allowed(method string, params map[string]any) bool {
	if method == "plugin" {
		t, _ := params["text"].(string)
		return strings.HasPrefix(t, "on ") || strings.HasPrefix(t, "off ")
	}
	return methods[method]
}

func fail(w http.ResponseWriter, err error) { http.Error(w, err.Error(), http.StatusBadRequest) }

func send(w http.ResponseWriter, v any) {
	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(v)
}

// Handler checks every request twice. Its one-time code (see sign.go) stops
// other programs and web pages from using the engine; the host check stops a
// website from pointing its own name at this address.
func Handler(a *App, host, key string) http.Handler {
	mux, guard := http.NewServeMux(), newGuard(key)
	if a.resumed {
		guard.from = time.Now().Truncate(time.Millisecond) // the page counts in milliseconds
	}
	for path, kind := range map[string]string{"index.html": "text/html", "app.css": "text/css", "app.js": "text/javascript"} {
		body, _ := files.ReadFile(path)
		at := "GET /" + path
		if path == "index.html" {
			at = "GET /{$}"
		}
		mux.HandleFunc(at, func(w http.ResponseWriter, _ *http.Request) {
			w.Header().Set("Content-Type", kind+"; charset=utf-8")
			_, _ = w.Write(body)
		})
	}
	handle := func(at string, h http.HandlerFunc) {
		mux.HandleFunc(at, func(w http.ResponseWriter, r *http.Request) {
			if err := guard.check(w, r); err != nil {
				http.Error(w, err.Error(), http.StatusForbidden)
				return
			}
			h(w, r)
		})
	}
	handle("GET /api/home", func(w http.ResponseWriter, _ *http.Request) {
		_, root := a.now()
		send(w, map[string]any{"root": root, "projects": projects(), "chats": chats(), "gallery": gallery()})
	})
	handle("POST /api/open", func(w http.ResponseWriter, r *http.Request) {
		var req struct{ Path string }
		if err := json.NewDecoder(http.MaxBytesReader(w, r.Body, 1<<16)).Decode(&req); err != nil {
			fail(w, err)
			return
		}
		if err := a.open(req.Path); err != nil {
			fail(w, err)
			return
		}
		w.WriteHeader(http.StatusNoContent)
	})
	handle("GET /api/chat/{id}", func(w http.ResponseWriter, r *http.Request) {
		path, err := chatPath(r.PathValue("id"))
		if err != nil {
			fail(w, err)
			return
		}
		b, err := os.ReadFile(path)
		if err != nil {
			http.Error(w, "that chat is not there any more", http.StatusNotFound)
			return
		}
		w.Header().Set("Content-Type", "application/json")
		_, _ = w.Write(b)
	})
	handle("PUT /api/chat/{id}", func(w http.ResponseWriter, r *http.Request) {
		var c chat
		path, err := chatPath(r.PathValue("id"))
		if err == nil {
			err = json.NewDecoder(http.MaxBytesReader(w, r.Body, 16<<20)).Decode(&c)
		}
		if err == nil {
			c.ID, c.Updated = r.PathValue("id"), time.Now()
			err = write(path, c)
		}
		if err != nil {
			fail(w, err)
			return
		}
		w.WriteHeader(http.StatusNoContent)
	})
	handle("DELETE /api/chat/{id}", func(w http.ResponseWriter, r *http.Request) {
		path, err := chatPath(r.PathValue("id"))
		if err == nil {
			err = os.Remove(path)
		}
		if err != nil && !errors.Is(err, os.ErrNotExist) {
			fail(w, err)
			return
		}
		w.WriteHeader(http.StatusNoContent)
	})
	handle("GET /api/file", func(w http.ResponseWriter, r *http.Request) {
		// OpenRoot refuses paths and links that lead out of the project.
		_, root := a.now()
		b, err := readIn(root, filepath.FromSlash(r.URL.Query().Get("path")), 2<<20)
		if err != nil || !utf8.Valid(b) {
			http.Error(w, "that file cannot be shown", http.StatusNotFound)
			return
		}
		w.Header().Set("Content-Type", "text/plain; charset=utf-8")
		_, _ = w.Write(b)
	})
	handle("GET /api/gallery", func(w http.ResponseWriter, _ *http.Request) { send(w, creations()) })
	handle("GET /api/media", func(w http.ResponseWriter, r *http.Request) {
		// Only files directly in the gallery folder, and only pictures and videos.
		name := r.URL.Query().Get("name")
		kind := kinds[strings.ToLower(filepath.Ext(name))]
		if kind == "" || name != filepath.Base(name) || strings.ContainsAny(name, `/\`) {
			http.Error(w, "unknown file", http.StatusBadRequest)
			return
		}
		b, err := readIn(gallery(), name, 1<<30)
		if err != nil {
			http.Error(w, "that file is not there any more", http.StatusNotFound)
			return
		}
		w.Header().Set("Content-Type", kind)
		_, _ = w.Write(b)
	})
	handle("POST /api/upload", func(w http.ResponseWriter, r *http.Request) {
		b, err := io.ReadAll(r.Body)
		if err != nil {
			fail(w, err)
			return
		}
		ext := map[string]string{"image/png": ".png", "image/jpeg": ".jpg"}[http.DetectContentType(b)]
		if ext == "" {
			fail(w, errors.New("only PNG and JPEG pictures can be added"))
			return
		}
		name := "added-" + time.Now().Format("20060102-150405.000") + ext
		if err := os.MkdirAll(gallery(), 0o755); err == nil {
			err = os.WriteFile(filepath.Join(gallery(), name), b, 0o644)
		}
		if err != nil {
			fail(w, err)
			return
		}
		send(w, map[string]string{"name": name})
	})
	handle("POST /api/browser", func(w http.ResponseWriter, r *http.Request) {
		var act browser.Action
		if err := json.NewDecoder(http.MaxBytesReader(w, r.Body, 1<<16)).Decode(&act); err != nil {
			fail(w, err)
			return
		}
		view, err := a.web.Do(act)
		if err != nil {
			fail(w, err)
			return
		}
		send(w, view)
	})
	handle("GET /api/update", func(w http.ResponseWriter, r *http.Request) {
		// Without the internet there is simply nothing new.
		s, _ := a.updates.Check(r.Context())
		send(w, s)
	})
	handle("POST /api/update", func(w http.ResponseWriter, r *http.Request) {
		v, err := a.updates.Install(r.Context())
		if err != nil {
			fail(w, err)
			return
		}
		send(w, map[string]string{"version": v})
		select {
		case a.again <- struct{}{}:
		default:
		}
	})
	handle("POST /api/cancel", func(w http.ResponseWriter, _ *http.Request) {
		e, _ := a.now()
		e.Cancel()
		w.WriteHeader(http.StatusNoContent)
	})
	handle("POST /api/call", func(w http.ResponseWriter, r *http.Request) {
		var req struct {
			Method string         `json:"method"`
			Params map[string]any `json:"params"`
		}
		if err := json.NewDecoder(http.MaxBytesReader(w, r.Body, 1<<20)).Decode(&req); err != nil || !allowed(req.Method, req.Params) {
			http.Error(w, "unknown request", http.StatusBadRequest)
			return
		}
		delete(req.Params, "add")
		e, _ := a.now()
		w.Header().Set("Content-Type", "application/x-ndjson")
		var mu sync.Mutex
		line := func(v any) {
			mu.Lock()
			defer mu.Unlock()
			_ = json.NewEncoder(w).Encode(v)
			_ = http.NewResponseController(w).Flush()
		}
		// Closing the page stops the work it asked for.
		stop := context.AfterFunc(r.Context(), e.Cancel)
		defer stop()
		res, err := e.Call(req.Method, req.Params, func(ev engine.Event) { line(map[string]any{"event": ev.Name, "data": ev.Data}) })
		if err != nil {
			line(map[string]any{"error": err.Error()})
			return
		}
		line(map[string]any{"result": res})
	})
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Host != host {
			http.Error(w, "wrong address", http.StatusForbidden)
			return
		}
		h := w.Header()
		h.Set("Content-Security-Policy", "default-src 'none'; style-src 'self'; script-src 'self'; connect-src 'self'; img-src data: blob:; media-src blob:; base-uri 'none'; form-action 'none'; frame-ancestors 'none'")
		h.Set("X-Content-Type-Options", "nosniff")
		h.Set("Referrer-Policy", "no-referrer")
		h.Set("Cache-Control", "no-store")
		mux.ServeHTTP(w, r)
	})
}

func readIn(dir, name string, limit int64) ([]byte, error) {
	d, err := os.OpenRoot(dir)
	if err != nil {
		return nil, err
	}
	defer d.Close()
	f, err := d.Open(name)
	if err != nil {
		return nil, err
	}
	defer f.Close()
	if st, err := f.Stat(); err != nil || !st.Mode().IsRegular() || st.Size() > limit {
		return nil, errors.New("not a readable file")
	}
	return io.ReadAll(f)
}

// Serve runs until ctx ends, or returns update.ErrRestart after an update.
// ready receives the address to open. After an update, port and key are those
// of the page that is still open, so it goes on with the new version.
func Serve(ctx context.Context, a *App, port, key string, ready func(url string)) error {
	l, err := net.Listen("tcp", net.JoinHostPort("127.0.0.1", port))
	if err != nil {
		return err
	}
	if a.resumed = key != ""; !a.resumed {
		b := make([]byte, 24)
		if _, err := rand.Read(b); err != nil {
			return err
		}
		key = hex.EncodeToString(b)
	}
	host := l.Addr().String()
	srv := &http.Server{Handler: Handler(a, host, key), ReadHeaderTimeout: 5 * time.Second}
	stopped := make(chan error, 1)
	go func() {
		select {
		case <-ctx.Done():
			stopped <- srv.Close()
		case <-a.again:
			// The page still gets its answer.
			end, stop := context.WithTimeout(context.Background(), 5*time.Second)
			defer stop()
			_ = srv.Shutdown(end)
			_ = srv.Close()
			stopped <- &Restart{Port: l.Addr().(*net.TCPAddr).Port, Key: key}
		}
	}()
	// After the #, so the key is never part of a request or a log.
	ready("http://" + host + "/#" + key)
	if err := srv.Serve(l); !errors.Is(err, http.ErrServerClosed) {
		return err
	}
	return <-stopped
}

// Restart is what Serve returns after an update: where the open page expects
// the new version, and the key it signs with.
type Restart struct {
	Port int
	Key  string
}

func (*Restart) Error() string { return update.ErrRestart.Error() }

// Is makes errors.Is(err, update.ErrRestart) true.
func (*Restart) Is(err error) bool { return err == update.ErrRestart }
