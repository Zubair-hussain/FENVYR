# read in ui/internal/update/update_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func read(app, name string) string
```

## Source

```
func read(app, name string) string {
	b, _ := os.ReadFile(filepath.Join(app, filepath.FromSlash(name)))
	return string(b)
}
```

[ui/internal/update/update_test.go, lines 114 to 117](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go#L114-L117)

## See also

- [ui/internal/update/update_test.go](../source/ui-update-update-test.md)
