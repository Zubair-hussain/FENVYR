# TestFilesWithKeysAndFilesOutsideAreNeverSent in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestFilesWithKeysAndFilesOutsideAreNeverSent(t *testing.T)
```

## Source

```
func TestFilesWithKeysAndFilesOutsideAreNeverSent(t *testing.T) {
	h, _, root := services(t, map[string]http.HandlerFunc{"/": func(http.ResponseWriter, *http.Request) { t.Error("something was sent") }})
	t.Setenv("OPENAI_API_KEY", "k")
	t.Setenv("ANTHROPIC_API_KEY", "k")
	_ = os.WriteFile(filepath.Join(filepath.Dir(root), "outside.txt"), []byte("private"), 0o644)
	for name, data := range map[string]string{".env": "A=1", ".env.local": "A=1", "server.pem": "x", "secrets.yml": "x", "app.bin": "\xff\xfe\x00", "large.txt": strings.Repeat("x", maxFile+1)} {
		_ = os.WriteFile(filepath.Join(root, name), []byte(data), 0o644)
	}
	for _, name := range []string{".env", ".ENV", ".env.local", "server.pem", "secrets.yml", "app.bin", "large.txt", "missing.txt", "../outside.txt", "config/../../outside.txt"} {
		for _, s := range []string{"openai", "claude"} {
			if _, _, err := run(h, s, "read @"+name); err == nil {
				t.Errorf("%s was sent to %s", name, s)
			}
		}
	}
}
```

[ui/internal/connect/connect_test.go, lines 206 to 221](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go#L206-L221)

## See also

- [ui/internal/connect/connect_test.go](../source/ui-connect-connect-test.md)
