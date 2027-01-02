# TestOnlyPicturesCanBeAdded in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestOnlyPicturesCanBeAdded(t *testing.T)
```

## Source

```
func TestOnlyPicturesCanBeAdded(t *testing.T) {
	t.Setenv("FENVYR_GALLERY", t.TempDir())
	a := app(&fake{})
	if w := ask(a, "POST", "/api/upload", "\x89PNG\r\n\x1a\nrest"); w.Code != 200 || !strings.Contains(w.Body.String(), ".png") {
		t.Error(w.Code, w.Body)
	}
	if w := ask(a, "POST", "/api/upload", "<script>"); w.Code != 400 {
		t.Error("a file that is not a picture was accepted")
	}
}
```

[ui/internal/webapp/webapp_test.go, lines 214 to 223](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp_test.go#L214-L223)

## See also

- [ui/internal/webapp/webapp_test.go](../source/ui-webapp-webapp-test.md)
