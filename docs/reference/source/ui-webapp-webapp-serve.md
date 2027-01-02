# Serve in ui/internal/webapp/webapp.go

[Documentation](../README.md) · Source reference

Serve runs until ctx ends, or returns update.ErrRestart after an update. ready receives the address to open. After an update, port and key are those of the page that is still open, so it goes on with the new version.

## Signature

```
func Serve(ctx context.Context, a *App, port, key string, ready func(url string)) error
```

## Source

```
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
```

## Called from

- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
- [ui/internal/connect/canva.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/canva.go)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)
- [ui/internal/webapp/webapp_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp_test.go)
- [ui/main.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go)

[ui/internal/webapp/webapp.go, lines 351 to 385](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go#L351-L385)

## See also

- [ui/internal/webapp/webapp.go](../source/ui-webapp-webapp.md)
