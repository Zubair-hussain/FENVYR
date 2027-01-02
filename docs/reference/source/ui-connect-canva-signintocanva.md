# signIntoCanva in ui/internal/connect/canva.go

[Documentation](../README.md) · Source reference

signIntoCanva sends the user to Canva and waits for the browser to come back.

## Signature

```
func signIntoCanva(ctx context.Context, h *Hub, with map[string]string, tell func(string)) error
```

## Source

```
func signIntoCanva(ctx context.Context, h *Hub, with map[string]string, tell func(string)) error {
	l, err := net.Listen("tcp", "127.0.0.1:"+canvaPort)
	if err != nil {
		return errors.New("another program uses port " + canvaPort + ", where Canva sends its answer. Close it and try again")
	}
	state, proof := randomText(), randomText()
	sum := sha256.Sum256([]byte(proof))
	type answer struct {
		code string
		err  error
	}
	got := make(chan answer, 1)
	mux := http.NewServeMux()
	mux.HandleFunc("GET /oauth/redirect", func(w http.ResponseWriter, r *http.Request) {
		q := r.URL.Query()
		if subtle.ConstantTimeCompare([]byte(q.Get("state")), []byte(state)) != 1 {
			http.Error(w, "This answer does not belong to your request.", http.StatusForbidden)
			return
		}
		a, say := answer{code: q.Get("code")}, "Canva is connected. You can close this page and go back to Fenvyr."
		if a.code == "" {
			a.err, say = errors.New("Canva was not connected: you did not approve it"), "Canva was not connected. You can close this page."
		}
		w.Header().Set("Content-Type", "text/plain; charset=utf-8")
		_, _ = w.Write([]byte(say))
		select {
		case got <- a:
		default:
		}
	})
	srv := &http.Server{Handler: mux, ReadHeaderTimeout: 5 * time.Second}
	go func() { _ = srv.Serve(l) }()
	defer func() {
		// Lets the last page reach the browser before the server ends.
		end, stop := context.WithTimeout(context.Background(), 2*time.Second)
		defer stop()
		_ = srv.Shutdown(end)
	}()
	page := canvaSignIn + "?" + url.Values{"client_id": {with["id"]}, "response_type": {"code"}, "scope": {canvaScopes}, "redirect_uri": {canvaBack()}, "state": {state},
		"code_challenge": {base64.RawURLEncoding.EncodeToString(sum[:])}, "code_challenge_method": {"S256"}}.Encode()
	tell("waiting for you to approve it in your browser")
	h.open(page)
	select {
	case <-ctx.Done():
		return ctx.Err()
	case <-time.After(5 * time.Minute):
		return errors.New("Canva did not answer within 5 minutes. Try again")
	case a := <-got:
		if a.err != nil {
			return a.err
		}
		return canvaToken(ctx, with, url.Values{"grant_type": {"authorization_code"}, "code": {a.code}, "code_verifier": {proof}, "redirect_uri": {canvaBack()}})
	}
}
```

[ui/internal/connect/canva.go, lines 48 to 101](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/canva.go#L48-L101)

## See also

- [ui/internal/connect/canva.go](../source/ui-connect-canva.md)
