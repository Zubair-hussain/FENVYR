# refuse in ui/internal/connect/connect_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func refuse(code int, text string) http.HandlerFunc
```

## Source

```
func refuse(code int, text string) http.HandlerFunc {
	return func(w http.ResponseWriter, _ *http.Request) {
		w.Header().Set("Content-Type", "application/json")
		w.WriteHeader(code)
		_, _ = io.WriteString(w, text)
	}
}
```

## Called from

- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)
- [ui/internal/connect/connect_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go)
- [ui/internal/connect/places_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/places_test.go)

[ui/internal/connect/connect_test.go, lines 71 to 77](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go#L71-L77)

## See also

- [ui/internal/connect/connect_test.go](../source/ui-connect-connect-test.md)
