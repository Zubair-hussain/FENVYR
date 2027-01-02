# hideKey in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

hideKey keeps the key for the cloud models off the screen.

## Signature

```
func hideKey(text string) string
```

## Source

```
func hideKey(text string) string { return cloudKey.ReplaceAllString(text, "fv_…") }
```

## Called from

- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)

[ui/internal/tui/tui.go, lines 532 to 532](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L532-L532)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
