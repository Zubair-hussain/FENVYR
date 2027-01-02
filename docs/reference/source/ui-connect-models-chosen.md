# chosen in ui/internal/connect/models.go

[Documentation](../README.md) · Source reference

chosen lets a variable name another model, because new ones come out often.

## Signature

```
func chosen(variable, usual string) string
```

## Source

```
func chosen(variable, usual string) string {
	if m := strings.TrimSpace(os.Getenv(variable)); m != "" {
		return m
	}
	return usual
}
```

## Called from

- [ui/internal/connect/models.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go)

[ui/internal/connect/models.go, lines 19 to 24](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go#L19-L24)

## See also

- [ui/internal/connect/models.go](../source/ui-connect-models.md)
