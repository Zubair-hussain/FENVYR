# installed in ui/internal/update/update.go

[Documentation](../README.md) · Source reference

## Signature

```
func installed() bool
```

## Source

```
func installed() bool {
	a, err1 := os.Stat(self())
	b, err2 := os.Stat(appDir())
	return err1 == nil && err2 == nil && os.SameFile(a, b)
}
```

## Called from

- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [ui/internal/update/update.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go)

[ui/internal/update/update.go, lines 155 to 159](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go#L155-L159)

## See also

- [ui/internal/update/update.go](../source/ui-update-update.md)
