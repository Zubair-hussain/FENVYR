# claudeError in ui/internal/connect/models.go

[Documentation](../README.md) · Source reference

## Signature

```
func claudeError(err error) error
```

## Source

```
func claudeError(err error) error {
	var e *anthropic.Error
	if errors.As(err, &e) {
		return refused("Claude", e.StatusCode, e.Message)
	}
	if err != nil {
		return unreachable("Claude", err)
	}
	return nil
}
```

## Called from

- [ui/internal/connect/models.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go)

[ui/internal/connect/models.go, lines 49 to 58](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go#L49-L58)

## See also

- [ui/internal/connect/models.go](../source/ui-connect-models.md)
