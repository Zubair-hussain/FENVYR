# TestACodeWorksOnceAndOnlyForItsOwnRequest in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestACodeWorksOnceAndOnlyForItsOwnRequest(t *testing.T)
```

## Source

```
func TestACodeWorksOnceAndOnlyForItsOwnRequest(t *testing.T) {
	const body = `{"method":"errors"}`
	h := Handler(app(&fake{}), "127.0.0.1:9", "secret")
	send := func(method, path, body, code string) int {
		r := httptest.NewRequest(method, path, strings.NewReader(body))
		r.Host = "127.0.0.1:9"
		r.Header.Set(signHeader, code)
		w := httptest.NewRecorder()
		h.ServeHTTP(w, r)
		return w.Code
	}
	code := func(age time.Duration) string {
		r := httptest.NewRequest("POST", "/api/call", nil)
		sign(r, "secret", body, age)
		return r.Header.Get(signHeader)
	}
	c := code(0)
	if send("POST", "/api/cancel", body, c) != 403 || send("POST", "/api/call?x=1", body, c) != 403 {
		t.Error("a code worked for another address")
	}
	if send("POST", "/api/call", body, c) != 200 {
		t.Error("a good request was refused")
	}
	if send("POST", "/api/call", body, c) != 403 {
		t.Error("a code worked twice")
	}
	if send("POST", "/api/call", `{"method":"fix"}`, code(0)) != 403 {
		t.Error("a changed request was accepted")
	}
	if send("POST", "/api/call", body, code(2*time.Minute)) != 403 || send("POST", "/api/call", body, code(-2*time.Minute)) != 403 {
		t.Error("a code from another time was accepted")
	}
	for _, bad := range []string{"", "...", "secret", c + ".", strings.Replace(c, ".", ".x", 1)} {
		if send("POST", "/api/call", body, bad) != 403 {
			t.Errorf("%q was accepted", bad)
		}
	}
}
```

[ui/internal/webapp/webapp_test.go, lines 79 to 116](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp_test.go#L79-L116)

## See also

- [ui/internal/webapp/webapp_test.go](../source/ui-webapp-webapp-test.md)
