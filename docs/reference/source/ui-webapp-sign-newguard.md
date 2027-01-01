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

[ui/internal/webapp/sign.go, lines 37 to 37](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/sign.go#L37-L37)

## See also

- [ui/internal/webapp/sign.go](../source/ui-webapp-sign.md)
