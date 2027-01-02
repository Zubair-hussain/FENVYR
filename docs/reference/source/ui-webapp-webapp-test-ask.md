# ask in ui/internal/webapp/webapp_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func ask(a *App, method, path, body string) *httptest.ResponseRecorder
```

## Source

```
func ask(a *App, method, path, body string) *httptest.ResponseRecorder {
	r := httptest.NewRequest(method, path, strings.NewReader(body))
	r.Host = "127.0.0.1:9"
	sign(r, "secret", body, 0)
	w := httptest.NewRecorder()
	Handler(a, "127.0.0.1:9", "secret").ServeHTTP(w, r)
	return w
}
```

[ui/internal/webapp/webapp_test.go, lines 147 to 154](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp_test.go#L147-L154)

## See also

- [ui/internal/webapp/webapp_test.go](../source/ui-webapp-webapp-test.md)
