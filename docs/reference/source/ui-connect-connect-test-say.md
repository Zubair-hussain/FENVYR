# say in ui/internal/connect/connect_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func say(text string) http.HandlerFunc
```

## Source

```
func say(text string) http.HandlerFunc {
	return func(w http.ResponseWriter, _ *http.Request) {
		w.Header().Set("Content-Type", "application/json")
		_, _ = io.WriteString(w, text)
	}
}
```

[ui/internal/connect/connect_test.go, lines 64 to 69](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go#L64-L69)

## See also

- [ui/internal/connect/connect_test.go](../source/ui-connect-connect-test.md)
