# unzip in ui/internal/update/update.go

[Documentation](../README.md) · Source reference

## Signature

```
func unzip(pack []byte, dir string) error
```

## Source

```
func unzip(pack []byte, dir string) error {
	z, err := zip.NewReader(bytes.NewReader(pack), int64(len(pack)))
	if err != nil {
		return err
	}
	for _, f := range z.File {
		if f.FileInfo().IsDir() || strings.HasSuffix(f.Name, `\`) {
			continue
		}
		r, err := f.Open()
		if err != nil {
			return err
		}
		err = place(dir, f.Name, 0o644, r)
		r.Close()
		if err != nil {
			return err
		}
	}
	return nil
}
```

## Called from

- [ui/internal/update/update.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go)

[ui/internal/update/update.go, lines 287 to 307](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go#L287-L307)

## See also

- [ui/internal/update/update.go](../source/ui-update-update.md)
