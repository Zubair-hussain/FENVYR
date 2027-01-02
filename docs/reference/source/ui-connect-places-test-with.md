# with in ui/internal/connect/places_test.go

[Documentation](../README.md) · Source reference

with checks the key and the question before it answers.

## Signature

```
func with(t *testing.T, want map[string]string, then http.HandlerFunc) http.HandlerFunc
```

## Source

```
func with(t *testing.T, want map[string]string, then http.HandlerFunc) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		if got := r.Header.Get("Authorization"); got != "Bearer k" {
			t.Errorf("%s came with %q", r.URL.Path, got)
		}
		for k, v := range want {
			if got := r.URL.Query().Get(k); got != v {
				t.Errorf("%s: %s is %q, not %q", r.URL.Path, k, got, v)
			}
		}
		then(w, r)
	}
}
```

[ui/internal/connect/places_test.go, lines 13 to 25](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/places_test.go#L13-L25)

## See also

- [ui/internal/connect/places_test.go](../source/ui-connect-places-test.md)
