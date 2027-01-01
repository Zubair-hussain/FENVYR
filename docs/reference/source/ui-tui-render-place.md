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

[ui/internal/tui/render.go, lines 370 to 370](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go#L370-L370)

## See also

- [ui/internal/tui/render.go](../source/ui-tui-render.md)
