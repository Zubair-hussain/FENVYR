# TestOnlyFilesFromTheGalleryAreServed in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestOnlyFilesFromTheGalleryAreServed(t *testing.T)
```

## Source

```
func TestOnlyFilesFromTheGalleryAreServed(t *testing.T) {
	dir := t.TempDir()
	t.Setenv("FENVYR_GALLERY", filepath.Join(dir, "gallery"))
	_ = os.Mkdir(filepath.Join(dir, "gallery"), 0o755)
	_ = os.WriteFile(filepath.Join(dir, "gallery", "fox.png"), []byte("fox"), 0o644)
	_ = os.WriteFile(filepath.Join(dir, "gallery", "notes.txt"), []byte("private"), 0o644)
	_ = os.WriteFile(filepath.Join(dir, "secret.png"), []byte("private"), 0o644)
	for _, c := range []struct {
		name, key string
		code      int
	}{{"fox.png", "secret", 200}, {"fox.png", "wrong", 403}, {"../secret.png", "secret", 400}, {`..\secret.png`, "secret", 400}, {"notes.txt", "secret", 400}, {"gone.png", "secret", 404}} {
		r := httptest.NewRequest(http.MethodGet, "/api/media?name="+url.QueryEscape(c.name), nil)
		r.Host = "127.0.0.1:9"
		sign(r, c.key, "", 0)
		w := httptest.NewRecorder()
		Handler(app(&fake{}), "127.0.0.1:9", "secret").ServeHTTP(w, r)
		if w.Code != c.code || strings.Contains(w.Body.String(), "private") {
			t.Errorf("%+v: got %d %q", c, w.Code, w.Body)
		}
	}
}
```

[ui/internal/webapp/webapp_test.go, lines 125 to 145](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp_test.go#L125-L145)

## See also

- [ui/internal/webapp/webapp_test.go](../source/ui-webapp-webapp-test.md)
