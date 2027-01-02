# read in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

read opens a text file of the project. OpenRoot refuses ways out of it.

## Signature

```
func (h *Hub) read(name string) ([]byte, error)
```

## Source

```
func (h *Hub) read(name string) ([]byte, error) {
	d, err := os.OpenRoot(h.root)
	if err != nil {
		return nil, err
	}
	defer d.Close()
	f, err := d.Open(filepath.FromSlash(name))
	if err != nil {
		return nil, errors.New("there is no such file in this project")
	}
	defer f.Close()
	st, err := f.Stat()
	if err != nil || !st.Mode().IsRegular() {
		return nil, errors.New("it is not a file")
	}
	if st.Size() > maxFile {
		return nil, errors.New("it is larger than 400 KB")
	}
	b, err := io.ReadAll(f)
	if err == nil && !utf8.Valid(b) {
		err = errors.New("it is not a text file")
	}
	return b, err
}
```

[ui/internal/connect/connect.go, lines 327 to 350](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L327-L350)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
