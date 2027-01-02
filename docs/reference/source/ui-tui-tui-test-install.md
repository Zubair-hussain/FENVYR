# Install in ui/internal/tui/tui_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func (u *updater) Install(context.Context) (string, error)
```

## Source

```
func (u *updater) Install(context.Context) (string, error) {
	u.installed = true
	return u.state.Latest, u.err
}
```

## Called from

- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)
- [ui/internal/update/update_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)
- [ui/main.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go)

[ui/internal/tui/tui_test.go, lines 277 to 280](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go#L277-L280)

## See also

- [ui/internal/tui/tui_test.go](../source/ui-tui-tui-test.md)
