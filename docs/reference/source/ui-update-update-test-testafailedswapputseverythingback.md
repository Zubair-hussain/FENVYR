# TestAFailedSwapPutsEverythingBack in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestAFailedSwapPutsEverythingBack(t *testing.T)
```

## Source

```
func TestAFailedSwapPutsEverythingBack(t *testing.T) {
	app := folder(t)
	if swap(app, filepath.Join(t.TempDir(), "missing")) == nil {
		t.Fatal("it should fail")
	}
	if read(app, exe("fenvyr")) != "old" || read(app, "plugins/gone.json") != "old" {
		t.Error("the old version did not come back")
	}
}
```

[ui/internal/update/update_test.go, lines 182 to 190](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go#L182-L190)

## See also

- [ui/internal/update/update_test.go](../source/ui-update-update-test.md)
