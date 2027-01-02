# TestVersionsAreComparedByNumber in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestVersionsAreComparedByNumber(t *testing.T)
```

## Source

```
func TestVersionsAreComparedByNumber(t *testing.T) {
	for _, c := range []struct {
		a, b string
		want bool
	}{{"0.1.10", "0.1.9", true}, {"0.1.9", "0.1.10", false}, {"1.0.0", "0.9.9", true}, {"0.1.2", "0.1.2", false}, {"", "0.1.2", false}, {"0.1", "0.0.1", false}, {"x.y.z", "0.0.1", false}} {
		if Newer(c.a, c.b) != c.want {
			t.Errorf("%+v", c)
		}
	}
}
```

[ui/internal/update/update_test.go, lines 22 to 31](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go#L22-L31)

## See also

- [ui/internal/update/update_test.go](../source/ui-update-update-test.md)
