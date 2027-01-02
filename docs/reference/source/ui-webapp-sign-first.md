# first in ui/internal/webapp/sign.go

[Documentation](../README.md) · Source reference

first remembers a nonce until its time could no longer be accepted anyway.

## Signature

```
func (g *guard) first(nonce string) bool
```

## Source

```
func (g *guard) first(nonce string) bool {
	g.mu.Lock()
	defer g.mu.Unlock()
	now := time.Now()
	for n, end := range g.used {
		if now.After(end) {
			delete(g.used, n)
		}
	}
	if _, again := g.used[nonce]; again {
		return false
	}
	g.used[nonce] = now.Add(2 * signLife)
	return true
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

[ui/internal/webapp/sign.go, lines 77 to 91](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/sign.go#L77-L91)

## See also

- [ui/internal/webapp/sign.go](../source/ui-webapp-sign.md)
