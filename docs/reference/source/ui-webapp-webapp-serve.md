# Serve in ui/internal/webapp/webapp.go

[Documentation](../README.md) · Source reference

Serve runs until ctx ends. ready receives the address to open.

## Signature

```
func Serve(ctx context.Context, a *App, port string, ready func(url string)) error
```

## Source

```
func Serve(ctx context.Context, a *App, port string, ready func(url string)) error {
	l, err := net.Listen("tcp", net.JoinHostPort("127.0.0.1", port))
	if err != nil {
		return err
	}
	b := make([]byte, 24)
	if _, err := rand.Read(b); err != nil {
		return err
	}
	key, host := hex.EncodeToString(b), l.Addr().String()
	srv := &http.Server{Handler: Handler(a, host, key), ReadHeaderTimeout: 5 * time.Second}
	go func() {
		<-ctx.Done()
		_ = srv.Close()
	}()
	// After the #, so the key is never part of a request or a log.
	ready("http://" + host + "/#" + key)
	if err := srv.Serve(l); !errors.Is(err, http.ErrServerClosed) {
		return err
	}
	return nil
}
```

## Called from

- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)
- [ui/main.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go)

[ui/internal/webapp/webapp.go, lines 303 to 324](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go#L303-L324)

## See also

- [ui/internal/webapp/webapp.go](../source/ui-webapp-webapp.md)
