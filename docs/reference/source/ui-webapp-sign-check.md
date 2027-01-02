# check in ui/internal/webapp/sign.go

[Documentation](../README.md) · Source reference

check reads the body only after the code has proved that the page sent it.

## Signature

```
func (g *guard) check(w http.ResponseWriter, r *http.Request) error
```

## Source

```
func (g *guard) check(w http.ResponseWriter, r *http.Request) error {
	p := strings.Split(r.Header.Get(signHeader), ".")
	if len(p) != 4 || len(p[1]) != 32 {
		return errors.New("open the app from the link Fenvyr printed")
	}
	at, nonce, body := p[0], p[1], p[2]
	got, err := hex.DecodeString(p[3])
	if err != nil || !hmac.Equal(got, g.code(r.Method, r.URL.RequestURI(), at, nonce, body)) {
		return errors.New("open the app from the link Fenvyr printed")
	}
	ms, err := strconv.ParseInt(at, 10, 64)
	if age := time.Since(time.UnixMilli(ms)); err != nil || age > signLife || age < -signLife || time.UnixMilli(ms).Before(g.from) {
		return errors.New("this request is too old. Try again")
	}
	if !g.first(nonce) {
		return errors.New("this request was already used")
	}
	b, err := io.ReadAll(http.MaxBytesReader(w, r.Body, maxBody))
	if err != nil {
		return errors.New("this is too large. A picture can be at most 40 MB")
	}
	if sum := sha256.Sum256(b); hex.EncodeToString(sum[:]) != body {
		return errors.New("this request was changed on its way")
	}
	r.Body = io.NopCloser(bytes.NewReader(b))
	return nil
}
```

## Called from

- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)
- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/plugin.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/plugin.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)

[ui/internal/webapp/sign.go, lines 48 to 74](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/sign.go#L48-L74)

## See also

- [ui/internal/webapp/sign.go](../source/ui-webapp-sign.md)
