# first in ui/internal/tui/render.go

[Documentation](../README.md) · Source reference

## Signature

```
func first(s string, n int) string
```

## Source

```
func first(s string, n int) string {
	l := strings.Split(strings.TrimSpace(clean(s)), "\n")
	if len(l) > n {
		l = append(l[:n], dim.Render("..."))
	}
	return strings.Join(l, "\n")
}
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/diag.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/diag.rs)
- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [ui/internal/tui/render.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go)
- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)
- [ui/internal/webapp/sign.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/sign.go)

[ui/internal/tui/render.go, lines 146 to 152](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go#L146-L152)

## See also

- [ui/internal/tui/render.go](../source/ui-tui-render.md)
