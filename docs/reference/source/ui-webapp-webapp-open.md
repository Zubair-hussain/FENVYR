# open in ui/internal/webapp/webapp.go

[Documentation](../README.md) · Source reference

## Signature

```
func (a *App) open(root string) error
```

## Source

```
func (a *App) open(root string) error {
	root = strings.Trim(strings.TrimSpace(root), `"`)
	if !filepath.IsAbs(root) {
		return errors.New(`write the full path of the folder, such as C:\code\shop`)
	}
	root = filepath.Clean(root)
	if st, err := os.Stat(root); err != nil || !st.IsDir() {
		return fmt.Errorf("there is no folder at %s", root)
	}
	e, err := a.start(root)
	if err != nil {
		return err
	}
	a.mu.Lock()
	old := a.engine
	a.engine, a.root = e, root
	a.mu.Unlock()
	old.Cancel()
	if c, ok := old.(interface{ Close() }); ok {
		c.Close()
	}
	remember(root)
	return nil
}
```

[ui/internal/webapp/webapp.go, lines 75 to 98](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go#L75-L98)

## See also

- [ui/internal/webapp/webapp.go](../source/ui-webapp-webapp.md)
