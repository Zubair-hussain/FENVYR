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

[ui/internal/webapp/webapp.go, lines 48 to 52](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go#L48-L52)

## See also

- [ui/internal/webapp/webapp.go](../source/ui-webapp-webapp.md)
