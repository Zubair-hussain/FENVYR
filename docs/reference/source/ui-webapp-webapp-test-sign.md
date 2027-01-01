# sign in ui/internal/webapp/webapp_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func sign(r *http.Request, key, body string, age time.Duration)
```

## Source

```
func sign(r *http.Request, key, body string, age time.Duration) {
	count++
	at, nonce, sum := strconv.FormatInt(time.Now().Add(-age).UnixMilli(), 10), fmt.Sprintf("%032d", count), sha256.Sum256([]byte(body))
	b := hex.EncodeToString(sum[:])
	r.Header.Set(signHeader, strings.Join([]string{at, nonce, b, hex.EncodeToString(newGuard(key).code(r.Method, r.URL.RequestURI(), at, nonce, b))}, "."))
}
```

[ui/internal/webapp/webapp_test.go, lines 35 to 40](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp_test.go#L35-L40)

## See also

- [ui/internal/webapp/webapp_test.go](../source/ui-webapp-webapp-test.md)
