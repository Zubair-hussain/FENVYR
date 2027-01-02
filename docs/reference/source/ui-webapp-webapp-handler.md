# Handler in ui/internal/webapp/webapp.go

[Documentation](../README.md) · Source reference

Handler checks every request twice. Its one-time code (see sign.go) stops other programs and web pages from using the engine; the host check stops a website from pointing its own name at this address.

## Signature

```
func Handler(a *App, host, key string) http.Handler
```

## Source

```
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
// … 148 more lines
```

## Called from

- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)
- [ui/internal/webapp/webapp_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp_test.go)

[ui/internal/webapp/webapp.go, lines 122 to 329](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go#L122-L329)

## See also

- [ui/internal/webapp/webapp.go](../source/ui-webapp-webapp.md)
