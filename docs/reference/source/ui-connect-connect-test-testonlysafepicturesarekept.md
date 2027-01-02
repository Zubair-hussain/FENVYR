# TestOnlySafePicturesAreKept in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestOnlySafePicturesAreKept(t *testing.T)
```

## Source

```
func TestOnlySafePicturesAreKept(t *testing.T) {
	services(t, map[string]http.HandlerFunc{"GET /page": say("<html>")})
	if _, _, err := keep(context.Background(), "Figma", testing_+"/page", "x"); err == nil {
		t.Error("a page was kept as a picture")
	}
	if _, _, err := keep(context.Background(), "Figma", "http://example.com/x.png", "x"); err == nil {
		t.Error("a picture came over an open connection")
	}
}
```

[ui/internal/connect/connect_test.go, lines 429 to 437](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go#L429-L437)

## See also

- [ui/internal/connect/connect_test.go](../source/ui-connect-connect-test.md)
