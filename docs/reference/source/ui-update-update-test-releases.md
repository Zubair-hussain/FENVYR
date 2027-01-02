# releases in ui/internal/update/update_test.go

[Documentation](../README.md) · Source reference

releases plays GitHub with version 9.0.0.

## Signature

```
func releases(t *testing.T, data []byte, sum string)
```

## Source

```
func releases(t *testing.T, data []byte, sum string) {
	t.Helper()
	if sum == "" {
		s := sha256.Sum256(data)
		sum = hex.EncodeToString(s[:])
	}
	mux := http.NewServeMux()
	mux.HandleFunc("/latest", func(w http.ResponseWriter, r *http.Request) { http.Redirect(w, r, "/tag/v9.0.0", http.StatusFound) })
	mux.HandleFunc("/download/v9.0.0/SHA256SUMS", func(w http.ResponseWriter, _ *http.Request) {
		_, _ = w.Write([]byte("00  other.zip\n" + sum + "  " + archive() + "\n"))
	})
	mux.HandleFunc("/download/v9.0.0/"+archive(), func(w http.ResponseWriter, _ *http.Request) { _, _ = w.Write(data) })
	srv := httptest.NewServer(mux)
	old := Releases
	Releases = srv.URL
	t.Cleanup(func() { srv.Close(); Releases = old })
}
```

## Called from

- [ui/internal/update/update_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go)

[ui/internal/update/update_test.go, lines 81 to 97](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go#L81-L97)

## See also

- [ui/internal/update/update_test.go](../source/ui-update-update-test.md)
