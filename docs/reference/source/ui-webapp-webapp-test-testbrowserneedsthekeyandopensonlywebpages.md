# TestBrowserNeedsTheKeyAndOpensOnlyWebPages in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestBrowserNeedsTheKeyAndOpensOnlyWebPages(t *testing.T)
```

## Source

```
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
```

[ui/internal/webapp/webapp_test.go, lines 225 to 236](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp_test.go#L225-L236)

## See also

- [ui/internal/webapp/webapp_test.go](../source/ui-webapp-webapp-test.md)
