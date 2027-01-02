# events in ui/internal/connect/connect_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func events(list ...string) http.HandlerFunc
```

## Source

```
func events(list ...string) http.HandlerFunc {
	return func(w http.ResponseWriter, _ *http.Request) {
		w.Header().Set("Content-Type", "text/event-stream")
		for _, e := range list {
			var v struct{ Type string }
			_ = json.Unmarshal([]byte(e), &v)
			fmt.Fprintf(w, "event: %s\ndata: %s\n\n", v.Type, e)
		}
	}
}
```

## Called from

- [ui/internal/connect/connect_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go)

[ui/internal/connect/connect_test.go, lines 170 to 179](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go#L170-L179)

## See also

- [ui/internal/connect/connect_test.go](../source/ui-connect-connect-test.md)
