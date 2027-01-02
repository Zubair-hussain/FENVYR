# newGuard in ui/internal/webapp/sign.go

[Documentation](../README.md) · Source reference

## Signature

```
func newGuard(key string) *guard
```

## Source

```
func newGuard(key string) *guard { return &guard{key: []byte(key), used: map[string]time.Time{}} }
```

## Called from

- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)
- [ui/internal/webapp/webapp_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp_test.go)

[ui/internal/webapp/sign.go, lines 39 to 39](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/sign.go#L39-L39)

## See also

- [ui/internal/webapp/sign.go](../source/ui-webapp-sign.md)
