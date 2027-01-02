# wanted in ui/internal/update/update.go

[Documentation](../README.md) · Source reference

## Signature

```
func wanted(sums, name string) string
```

## Source

```
func wanted(sums, name string) string {
	for _, l := range strings.Split(sums, "\n") {
		if f := strings.Fields(l); len(f) == 2 && strings.TrimPrefix(f[1], "*") == name {
			return f[0]
		}
	}
	return "none"
}
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [ui/internal/update/update.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go)

[ui/internal/update/update.go, lines 236 to 243](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go#L236-L243)

## See also

- [ui/internal/update/update.go](../source/ui-update-update.md)
