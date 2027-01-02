# holds in ui/internal/connect/places_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func holds(t *testing.T, answer string, parts ...string)
```

## Source

```
func holds(t *testing.T, answer string, parts ...string) {
	t.Helper()
	for _, p := range parts {
		if !strings.Contains(answer, p) {
			t.Errorf("%q is missing in:\n%s", p, answer)
		}
	}
}
```

## Called from

- [ui/internal/connect/places_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/places_test.go)

[ui/internal/connect/places_test.go, lines 27 to 34](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/places_test.go#L27-L34)

## See also

- [ui/internal/connect/places_test.go](../source/ui-connect-places-test.md)
