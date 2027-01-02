# now in ui/internal/webapp/webapp.go

[Documentation](../README.md) · Source reference

## Signature

```
func (a *App) now() (Engine, string)
```

## Source

```
func (a *App) now() (Engine, string) {
	a.mu.Lock()
	defer a.mu.Unlock()
	return a.engine, a.root
}
```

[ui/internal/webapp/webapp.go, lines 57 to 61](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go#L57-L61)

## See also

- [ui/internal/webapp/webapp.go](../source/ui-webapp-webapp.md)
