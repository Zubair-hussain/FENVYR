# TestOnlyThePageWithTheKeyGetsIn in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestOnlyThePageWithTheKeyGetsIn(t *testing.T)
```

## Source

```
func TestOnlyThePageWithTheKeyGetsIn(t *testing.T) {
	for _, c := range []struct {
		host, key, body string
		code            int
	}{
		{"127.0.0.1:9", "secret", `{"method":"errors"}`, 200},
		{"127.0.0.1:9", "wrong", `{"method":"errors"}`, 403},
		{"127.0.0.1:9", "", `{"method":"errors"}`, 403},
		{"evil.example", "secret", `{"method":"errors"}`, 403},
		{"127.0.0.1:9", "secret", `{"method":"serve"}`, 400},
		{"127.0.0.1:9", "secret", `nonsense`, 400},
		{"127.0.0.1:9", "secret", `{"method":"plugin","params":{"text":"off review"}}`, 200},
		{"127.0.0.1:9", "secret", `{"method":"plugin","params":{"text":"add C:/x"}}`, 400},
		{"127.0.0.1:9", "secret", `{"method":"connect","params":{"name":"figma"}}`, 200},
		{"127.0.0.1:9", "wrong", `{"method":"connect","params":{"name":"figma"}}`, 403},
	} {
		f := &fake{}
		w := post(f, c.host, c.key, c.body)
		if w.Code != c.code || (f.called != "") != (c.code == 200) {
			t.Errorf("%+v: got %d, called %q", c, w.Code, f.called)
		}
	}
}
```

[ui/internal/webapp/webapp_test.go, lines 55 to 77](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp_test.go#L55-L77)

## See also

- [ui/internal/webapp/webapp_test.go](../source/ui-webapp-webapp-test.md)
