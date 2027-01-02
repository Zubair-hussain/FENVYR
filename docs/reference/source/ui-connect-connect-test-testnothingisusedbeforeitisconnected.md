# TestNothingIsUsedBeforeItIsConnected in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestNothingIsUsedBeforeItIsConnected(t *testing.T)
```

## Source

```
func TestNothingIsUsedBeforeItIsConnected(t *testing.T) {
	h, f, _ := services(t, nil)
	for _, s := range Services {
		if _, _, err := run(h, s.Name, "hello"); err == nil || !strings.Contains(err.Error(), "fenvyr connect "+s.Name) {
			t.Errorf("%s: %v", s.Name, err)
		}
	}
	if f.called != 0 {
		t.Error("the engine was asked")
	}
	if _, _, err := run(h, "review", "x"); err != nil || f.called != 1 {
		t.Error("another plugin did not reach the engine", err)
	}
}
```

[ui/internal/connect/connect_test.go, lines 98 to 111](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go#L98-L111)

## See also

- [ui/internal/connect/connect_test.go](../source/ui-connect-connect-test.md)
