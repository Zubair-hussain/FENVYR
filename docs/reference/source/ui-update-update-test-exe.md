# exe in ui/internal/update/update_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func exe(name string) string
```

## Source

```
func exe(name string) string {
	if runtime.GOOS == "windows" {
		return name + ".exe"
	}
	return name
}
```

[ui/internal/update/update_test.go, lines 33 to 38](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go#L33-L38)

## See also

- [ui/internal/update/update_test.go](../source/ui-update-update-test.md)
