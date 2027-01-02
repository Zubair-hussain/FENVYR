# place in ui/internal/tui/render.go

[Documentation](../README.md) · Source reference

place lets hits print themselves without repeating the conversion above.

## Signature

```
func (p place) place() string
```

## Source

```
func (p place) place() string { return p.String() }
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [ui/internal/tui/render.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go)
- [ui/internal/update/update.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go)

[ui/internal/tui/render.go, lines 456 to 456](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go#L456-L456)

## See also

- [ui/internal/tui/render.go](../source/ui-tui-render.md)
