# Check in ui/internal/tui/tui_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func (u *updater) Check(context.Context) (update.State, error)
```

## Source

```
func (u *updater) Check(context.Context) (update.State, error) { return u.state, nil }
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)
- [ui/internal/update/update.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go)
- [ui/internal/update/update_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)
- [ui/main.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go)

[ui/internal/tui/tui_test.go, lines 276 to 276](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go#L276-L276)

## See also

- [ui/internal/tui/tui_test.go](../source/ui-tui-tui-test.md)
