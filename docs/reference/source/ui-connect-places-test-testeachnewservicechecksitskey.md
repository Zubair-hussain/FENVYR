# TestEachNewServiceChecksItsKey in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestEachNewServiceChecksItsKey(t *testing.T)
```

## Source

```
func TestEachNewServiceChecksItsKey(t *testing.T) {
	no := refuse(401, `{"message":"bad key"}`)
	h, _, _ := services(t, map[string]http.HandlerFunc{
		"GET /github/user": no, "GET /gitlab/user": no, "GET /notion/users/me": no, "GET /slack/auth.test": say(`{"ok":false,"error":"invalid_auth"}`)})
	for _, s := range []*Service{github, gitlab, notion, slack} {
		if err := join(h, s.Name, map[string]any{"key": "wrong"}); err == nil || !strings.Contains(err.Error(), "did not accept the key") || keys(s) != nil {
			t.Errorf("%s: %v", s.Name, err)
		}
	}
	h, _, _ = services(t, map[string]http.HandlerFunc{
		"GET /github/user": with(t, nil, say(`{"login":"a"}`)), "GET /gitlab/user": with(t, nil, say(`{"username":"a"}`)),
		"GET /notion/users/me": with(t, nil, say(`{"id":"a"}`)), "GET /slack/auth.test": with(t, nil, say(`{"ok":true}`))})
	for _, s := range []*Service{github, gitlab, notion, slack} {
		if err := join(h, s.Name, map[string]any{"key": "k"}); err != nil || keys(s)["key"] != "k" {
			t.Errorf("%s: %v", s.Name, err)
		}
	}
}
```

[ui/internal/connect/places_test.go, lines 36 to 53](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/places_test.go#L36-L53)

## See also

- [ui/internal/connect/places_test.go](../source/ui-connect-places-test.md)
