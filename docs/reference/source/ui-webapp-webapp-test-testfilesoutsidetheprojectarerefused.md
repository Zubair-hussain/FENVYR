# TestFilesOutsideTheProjectAreRefused in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestFilesOutsideTheProjectAreRefused(t *testing.T)
```

## Source

```
func TestFilesOutsideTheProjectAreRefused(t *testing.T) {
	dir := t.TempDir()
	_ = os.MkdirAll(filepath.Join(dir, "shop", "src"), 0o755)
	_ = os.WriteFile(filepath.Join(dir, "shop", "src", "a.go"), []byte("package a"), 0o644)
	_ = os.WriteFile(filepath.Join(dir, "secret.txt"), []byte("private"), 0o644)
	a := &App{engine: &fake{}, root: filepath.Join(dir, "shop")}
	if w := ask(a, "GET", "/api/file?path=src/a.go", ""); w.Body.String() != "package a" {
		t.Error("the file was not shown", w.Code, w.Body)
	}
	for _, p := range []string{"../secret.txt", "src/../../secret.txt", filepath.Join(dir, "secret.txt"), "src"} {
		if w := ask(a, "GET", "/api/file?path="+url.QueryEscape(p), ""); w.Code == 200 {
			t.Errorf("%s was shown", p)
		}
	}
}
```

[ui/internal/webapp/webapp_test.go, lines 179 to 193](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp_test.go#L179-L193)

## See also

- [ui/internal/webapp/webapp_test.go](../source/ui-webapp-webapp-test.md)
