# post in ui/internal/webapp/webapp_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func post(f *fake, host, key, body string) *httptest.ResponseRecorder
```

## Source

```
func post(f *fake, host, key, body string) *httptest.ResponseRecorder {
	r := httptest.NewRequest(http.MethodPost, "/api/call", strings.NewReader(body))
	r.Host = host
	sign(r, key, body, 0)
	w := httptest.NewRecorder()
	Handler(app(f), "127.0.0.1:9", "secret").ServeHTTP(w, r)
	return w
}
```

[ui/internal/webapp/webapp_test.go, lines 46 to 53](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp_test.go#L46-L53)

## See also

- [ui/internal/webapp/webapp_test.go](../source/ui-webapp-webapp-test.md)
