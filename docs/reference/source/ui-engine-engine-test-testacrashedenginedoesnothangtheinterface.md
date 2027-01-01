# TestACrashedEngineDoesNotHangTheInterface in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestACrashedEngineDoesNotHangTheInterface(t *testing.T)
```

## Source

```
func TestACrashedEngineDoesNotHangTheInterface(t *testing.T) {
	c := fake(t)
	if _, err := c.Call("die", nil, nil); err == nil {
		t.Fatal("expected an error")
	}
	if _, err := c.Call("echo", nil, nil); err == nil {
		t.Fatal("expected later calls to fail too")
	}
}
```

[ui/internal/engine/engine_test.go, lines 78 to 86](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine_test.go#L78-L86)

## See also

- [ui/internal/engine/engine_test.go](../source/ui-engine-engine-test.md)
