# TestKeysDoNotFollowToAnotherSite in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestKeysDoNotFollowToAnotherSite(t *testing.T)
```

## Source

```
func TestKeysDoNotFollowToAnotherSite(t *testing.T) {
	other := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Header.Get("Authorization") != "" || r.Header.Get("X-Figma-Token") != "" {
			t.Error("a key went to another site")
		}
		say(`{}`)(w, r)
	}))
	defer other.Close()
	u, _ := url.Parse(other.URL)
	first := httptest.NewServer(http.RedirectHandler("http://localhost:"+u.Port(), http.StatusFound))
	defer first.Close()
	res, err := fetch(t.Context(), "X", "GET", first.URL, map[string]string{"Authorization": "Bearer k", "X-Figma-Token": "k"}, nil)
	if err != nil {
		t.Fatal(err)
	}
	res.Body.Close()
}
```

[ui/internal/connect/places_test.go, lines 228 to 244](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/places_test.go#L228-L244)

## See also

- [ui/internal/connect/places_test.go](../source/ui-connect-places-test.md)
