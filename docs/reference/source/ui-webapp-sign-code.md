# code in ui/internal/webapp/sign.go

[Documentation](../README.md) · Source reference

## Signature

```
func (g *guard) code(method, address, at, nonce, body string) []byte
```

## Source

```
func (g *guard) code(method, address, at, nonce, body string) []byte {
	m := hmac.New(sha256.New, g.key)
	_, _ = io.WriteString(m, strings.Join([]string{method, address, at, nonce, body}, "\n"))
	return m.Sum(nil)
}
```

[ui/internal/webapp/sign.go, lines 39 to 43](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/sign.go#L39-L43)

## See also

- [ui/internal/webapp/sign.go](../source/ui-webapp-sign.md)
