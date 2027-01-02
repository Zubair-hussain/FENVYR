# Clean in ui/internal/update/update.go

[Documentation](../README.md) · Source reference

Clean removes what an earlier update left behind.

## Signature

```
func Clean()
```

## Source

```
func Clean() {
	left, _ := filepath.Glob(filepath.Join(home.Dir(), "app.old-*"))
	for _, d := range left {
		_ = os.RemoveAll(d)
	}
}
```

## Called from

- [ui/internal/update/update_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)
- [ui/main.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go)

[ui/internal/update/update.go, lines 378 to 383](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go#L378-L383)

## See also

- [ui/internal/update/update.go](../source/ui-update-update.md)
