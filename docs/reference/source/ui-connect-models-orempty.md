# orEmpty in ui/internal/connect/models.go

[Documentation](../README.md) · Source reference

## Signature

```
func orEmpty(err error) error
```

## Source

```
func orEmpty(err error) error {
	if err == nil {
		err = errors.New("write a question after the command")
	}
	return err
}
```

## Called from

- [ui/internal/connect/models.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go)

[ui/internal/connect/models.go, lines 106 to 111](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go#L106-L111)

## See also

- [ui/internal/connect/models.go](../source/ui-connect-models.md)
