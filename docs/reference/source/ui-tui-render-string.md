# String in ui/internal/tui/render.go

[Documentation](../README.md) · Source reference

## Signature

```
func (p place) String() string
```

## Source

```
func (p place) String() string { return blue.Render(clean(fmt.Sprintf("%s:%d", p.File, p.Line))) }
```

## Called from

- [ui/internal/tui/picture.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/picture.go)
- [ui/internal/tui/render.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go)
- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)
- [ui/internal/webapp/webapp_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp_test.go)

[ui/internal/tui/render.go, lines 42 to 42](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go#L42-L42)

## See also

- [ui/internal/tui/render.go](../source/ui-tui-render.md)
