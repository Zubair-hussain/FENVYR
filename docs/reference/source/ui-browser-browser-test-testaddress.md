# TestAddress in ui/internal/browser/browser_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func TestAddress(t *testing.T)
```

## Source

```
func TestAddress(t *testing.T) {
	for typed, want := range map[string]string{
		"example.com":           "https://example.com",
		"localhost:3000/a":      "http://localhost:3000/a",
		"http://127.0.0.1:8":    "http://127.0.0.1:8",
		"rust borrow checker":   "https://duckduckgo.com/?q=rust+borrow+checker",
		"error: no such thing":  "https://duckduckgo.com/?q=error%3A+no+such+thing",
		"file:///etc/passwd":    "",
		"javascript:alert(1)":   "",
		"data:text/html,x":      "",
		"chrome://settings":     "",
		"about:blank":           "",
		"  HTTPS://Example.com": "https://Example.com",
	} {
		got, err := Address(typed)
		if got != want || (want == "") != (err != nil) {
			t.Errorf("%q: got %q, %v; want %q", typed, got, err, want)
		}
	}
}
```

[ui/internal/browser/browser_test.go, lines 12 to 31](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser_test.go#L12-L31)

## See also

- [ui/internal/browser/browser_test.go](../source/ui-browser-browser-test.md)
