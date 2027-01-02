# whole in ui/internal/update/update_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func whole() map[string]string
```

## Source

```
func whole() map[string]string {
	return map[string]string{exe("fenvyr"): "new", exe("fenvyr-engine"): "new", "plugins/seo.json": "new"}
}
```

## Called from

- [ui/internal/connect/code.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go)
- [ui/internal/update/update_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go)

[ui/internal/update/update_test.go, lines 119 to 121](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go#L119-L121)

## See also

- [ui/internal/update/update_test.go](../source/ui-update-update-test.md)
