# self in ui/internal/update/update.go

[Documentation](../README.md) · Source reference

self is this program&#x27;s own folder.

## Signature

```
func self() string
```

## Source

```
func self() string {
	p, err := os.Executable()
	if err != nil {
		return ""
	}
	if real, err := filepath.EvalSymlinks(p); err == nil {
		p = real
	}
	return filepath.Dir(p)
}
```

[ui/internal/update/update.go, lines 144 to 153](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go#L144-L153)

## See also

- [ui/internal/update/update.go](../source/ui-update-update.md)
