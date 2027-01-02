# randomText in ui/internal/connect/canva.go

[Documentation](../README.md) · Source reference

## Signature

```
func randomText() string
```

## Source

```
func randomText() string {
	b := make([]byte, 48)
	_, _ = rand.Read(b)
	return base64.RawURLEncoding.EncodeToString(b)
}
```

## Called from

- [ui/internal/connect/canva.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/canva.go)

[ui/internal/connect/canva.go, lines 41 to 45](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/canva.go#L41-L45)

## See also

- [ui/internal/connect/canva.go](../source/ui-connect-canva.md)
