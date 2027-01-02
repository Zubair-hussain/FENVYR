# TestAnUpdateNeedsTheKeyAndANewerVersion in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestAnUpdateNeedsTheKeyAndANewerVersion(t *testing.T)
```

## Source

```
func TestAnUpdateNeedsTheKeyAndANewerVersion(t *testing.T) {
	t.Setenv("FENVYR_HOME", t.TempDir())
	t.Setenv("FENVYR_NO_UPDATE", "1")
	a := app(&fake{})
	a.again = make(chan struct{}, 1)
	if w := ask(a, "GET", "/api/update", ""); w.Code != 200 || !strings.Contains(w.Body.String(), `"newer":false`) {
		t.Error(w.Code, w.Body)
	}
	if w := ask(a, "POST", "/api/update", ""); w.Code != 400 || len(a.again) != 0 {
		t.Error("it restarted without a new version", w.Code, w.Body)
	}
	r := httptest.NewRequest("POST", "/api/update", nil)
	r.Host = "127.0.0.1:9"
	sign(r, "wrong", "", 0)
	w := httptest.NewRecorder()
	if Handler(a, "127.0.0.1:9", "secret").ServeHTTP(w, r); w.Code != 403 {
		t.Error("anybody can start an update", w.Code)
	}
}
```

[ui/internal/webapp/webapp_test.go, lines 238 to 256](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp_test.go#L238-L256)

## See also

- [ui/internal/webapp/webapp_test.go](../source/ui-webapp-webapp-test.md)
