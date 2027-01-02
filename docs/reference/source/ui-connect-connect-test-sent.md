# sent in ui/internal/connect/connect_test.go

[Documentation](../README.md) · Source reference

sent keeps what a service received.

## Signature

```
func sent(body *string, then http.HandlerFunc) http.HandlerFunc
```

## Source

```
func sent(body *string, then http.HandlerFunc) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		b, _ := io.ReadAll(r.Body)
		*body = string(b)
		then(w, r)
	}
}
```

[ui/internal/connect/connect_test.go, lines 162 to 168](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go#L162-L168)

## See also

- [ui/internal/connect/connect_test.go](../source/ui-connect-connect-test.md)
