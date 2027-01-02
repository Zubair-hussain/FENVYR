# place in ui/internal/update/update.go

[Documentation](../README.md) · Source reference

place writes one file of an archive. A name that leads out of the folder is refused.

## Signature

```
func place(dir, name string, mode fs.FileMode, from io.Reader) error
```

## Source

```
func place(dir, name string, mode fs.FileMode, from io.Reader) error {
	name = filepath.FromSlash(strings.ReplaceAll(name, `\`, "/"))
	if !filepath.IsLocal(name) {
		return fmt.Errorf("%q leads out of the folder", name)
	}
	to := filepath.Join(dir, name)
	if err := os.MkdirAll(filepath.Dir(to), 0o755); err != nil {
		return err
	}
	f, err := os.OpenFile(to, os.O_CREATE|os.O_EXCL|os.O_WRONLY, mode&0o755|0o600)
	if err != nil {
		return err
	}
	// The archive was checked against its hash, so its size is what was published.
	_, err = io.Copy(f, from)
	return errors.Join(err, f.Close())
}
```

## Called from

- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [ui/internal/tui/render.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go)
- [ui/internal/update/update.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go)

[ui/internal/update/update.go, lines 269 to 285](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go#L269-L285)

## See also

- [ui/internal/update/update.go](../source/ui-update-update.md)
