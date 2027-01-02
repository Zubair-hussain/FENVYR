# arch in ui/internal/update/update.go

[Documentation](../README.md) · Source reference

## Signature

```
func arch() string
```

## Source

```
func arch() string {
	if runtime.GOARCH == "amd64" {
		return "x64"
	}
	return runtime.GOARCH
}
```

[ui/internal/update/update.go, lines 172 to 177](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go#L172-L177)

## See also

- [ui/internal/update/update.go](../source/ui-update-update.md)
