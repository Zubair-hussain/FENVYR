# unreachable in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

## Signature

```
func unreachable(title string, err error) error
```

## Source

```
func unreachable(title string, err error) error {
	var inner interface{ Unwrap() error }
	if errors.As(err, &inner) && inner.Unwrap() != nil {
		err = inner.Unwrap() // without the address, which can be long
	}
	return fmt.Errorf("%s cannot be reached. Check your internet connection (%w)", title, err)
}
```

## Called from

- [ui/internal/connect/connect.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go)
- [ui/internal/connect/connect_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go)
- [ui/internal/connect/models.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go)

[ui/internal/connect/connect.go, lines 401 to 407](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L401-L407)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
