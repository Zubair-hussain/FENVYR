# untar in ui/internal/update/update.go

[Documentation](../README.md) · Source reference

## Signature

```
func untar(pack []byte, dir string) error
```

## Source

```
func untar(pack []byte, dir string) error {
	g, err := gzip.NewReader(bytes.NewReader(pack))
	if err != nil {
		return err
	}
	t := tar.NewReader(g)
	for {
		h, err := t.Next()
		if err == io.EOF {
			return nil
		}
		if err != nil {
			return err
		}
		switch h.Typeflag {
		case tar.TypeDir:
		case tar.TypeReg:
			if err := place(dir, h.Name, h.FileInfo().Mode(), t); err != nil {
				return err
			}
		default:
			return fmt.Errorf("%q is neither a file nor a folder", h.Name)
		}
	}
}
```

## Called from

- [ui/internal/update/update.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go)
- [ui/internal/update/update_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go)

[ui/internal/update/update.go, lines 309 to 333](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go#L309-L333)

## See also

- [ui/internal/update/update.go](../source/ui-update-update.md)
