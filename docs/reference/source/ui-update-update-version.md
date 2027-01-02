# version in ui/internal/update/update.go

[Documentation](../README.md) · Source reference

version asks the engine, because both programs are always installed together.

## Signature

```
func version() string
```

## Source

```
func version() string {
	path, err := engine.Path()
	if err != nil {
		return ""
	}
	out, err := exec.Command(path, "--version").Output()
	if err != nil {
		return ""
	}
	return number.FindString(string(out))
}
```

## Called from

- [ui/internal/update/update.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go)

[ui/internal/update/update.go, lines 66 to 76](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go#L66-L76)

## See also

- [ui/internal/update/update.go](../source/ui-update-update.md)
