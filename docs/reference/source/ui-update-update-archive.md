# archive in ui/internal/update/update.go

[Documentation](../README.md) · Source reference

archive is the name of the download for this computer. See scripts/package.sh.

## Signature

```
func archive() string
```

## Source

```
func archive() string {
	switch runtime.GOOS {
	case "windows":
		return "fenvyr-windows-x64.zip"
	case "darwin":
		return "fenvyr-macos-" + arch() + ".tar.gz"
	}
	return "fenvyr-linux-" + arch() + ".tar.gz"
}
```

## Called from

- [ui/internal/update/update.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go)
- [ui/internal/update/update_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go)

[ui/internal/update/update.go, lines 162 to 170](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go#L162-L170)

## See also

- [ui/internal/update/update.go](../source/ui-update-update.md)
