# New in ui/internal/webapp/webapp.go

[Documentation](../README.md) · Source reference

## Signature

```
func New(e Engine, root string, start func(string) (Engine, error)) *App
```

## Source

```
func New(e Engine, root string, start func(string) (Engine, error)) *App {
	remember(root)
	return &App{engine: e, root: root, start: start, web: browser.Browser{Profile: filepath.Join(dataDir(), "browser")}, again: make(chan struct{}, 1)}
}
```

[ui/internal/webapp/webapp.go, lines 52 to 55](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go#L52-L55)

## See also

- [ui/internal/webapp/webapp.go](../source/ui-webapp-webapp.md)
