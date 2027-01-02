# Newer in ui/internal/update/update.go

[Documentation](../README.md) · Source reference

Newer compares versions by their numbers: 0.1.10 is newer than 0.1.9.

## Signature

```
func Newer(a, b string) bool
```

## Source

```
func Newer(a, b string) bool {
	x, y := strings.Split(a, "."), strings.Split(b, ".")
	if len(x) != 3 || len(y) != 3 {
		return false
	}
	for i := range x {
		m, err1 := strconv.Atoi(x[i])
		n, err2 := strconv.Atoi(y[i])
		if err1 != nil || err2 != nil {
			return false
		}
		if m != n {
			return m > n
		}
	}
	return false
}
```

## Called from

- [ui/internal/update/update.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go)
- [ui/internal/update/update_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go)

[ui/internal/update/update.go, lines 79 to 95](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go#L79-L95)

## See also

- [ui/internal/update/update.go](../source/ui-update-update.md)
