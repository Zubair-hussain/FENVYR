# say in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

say adds the assistant&#x27;s words, step adds what it did and what came of it.

## Signature

```
func (m *Model) say(text string)
```

## Source

```
func (m *Model) say(text string) { m.log = append(m.log, hang("● ", strings.TrimSpace(text), m.w)) }
```

[ui/internal/tui/tui.go, lines 242 to 242](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L242-L242)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
