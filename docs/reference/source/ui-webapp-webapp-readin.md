# readIn in ui/internal/webapp/webapp.go

[Documentation](../README.md) · Source reference

## Signature

```
func readIn(dir, name string, limit int64) ([]byte, error)
```

## Source

```
func readIn(dir, name string, limit int64) ([]byte, error) {
	d, err := os.OpenRoot(dir)
	if err != nil {
		return nil, err
	}
	defer d.Close()
	f, err := d.Open(name)
	if err != nil {
		return nil, err
	}
	defer f.Close()
	if st, err := f.Stat(); err != nil || !st.Mode().IsRegular() || st.Size() > limit {
		return nil, errors.New("not a readable file")
	}
	return io.ReadAll(f)
}
```

## Called from

- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)

[ui/internal/webapp/webapp.go, lines 331 to 346](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go#L331-L346)

## See also

- [ui/internal/webapp/webapp.go](../source/ui-webapp-webapp.md)
