# refused in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

## Signature

```
func refused(title string, code int, why string) error
```

## Source

```
func refused(title string, code int, why string) error {
	what := fmt.Sprintf("%s answered with error %d", title, code)
	switch {
	case code == 401:
		what = title + " did not accept the key. Connect it again with a new one"
	case code == 403:
		what = title + " does not allow this with your key"
	case code == 404:
		what = title + " cannot find it, or your key may not see it"
	case code == 429:
		what = title + " wants you to wait, or your account has no credit left"
	case code >= 500:
		what = title + " has a problem right now. Try again later"
	}
	if why = strings.TrimSpace(why); why != "" {
		if len(why) > 400 {
			why = strings.ToValidUTF8(why[:400], "") + "..."
		}
		what += ": " + why
	}
	return errors.New(what)
}
```

## Called from

- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)
- [ui/internal/connect/connect.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go)
- [ui/internal/connect/connect_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go)
- [ui/internal/connect/models.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go)
- [ui/internal/connect/slack.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/slack.go)

[ui/internal/connect/connect.go, lines 432 to 453](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L432-L453)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
