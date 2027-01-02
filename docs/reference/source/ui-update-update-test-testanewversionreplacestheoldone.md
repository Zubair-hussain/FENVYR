# TestANewVersionReplacesTheOldOne in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestANewVersionReplacesTheOldOne(t *testing.T)
```

## Source

```
func TestANewVersionReplacesTheOldOne(t *testing.T) {
	app := folder(t)
	releases(t, pack(t, whole()), "")
	if err := install(context.Background(), Releases+"/download/v9.0.0/", app); err != nil {
		t.Fatal(err)
	}
	for n := range whole() {
		if read(app, n) != "new" {
			t.Errorf("%s was not replaced", n)
		}
	}
	if read(app, "plugins/gone.json") != "" {
		t.Error("an old file is still there")
	}
	if left, _ := filepath.Glob(filepath.Join(filepath.Dir(app), "app.*")); len(left) != 0 {
		t.Error("left behind:", left)
	}
}
```

[ui/internal/update/update_test.go, lines 123 to 140](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go#L123-L140)

## See also

- [ui/internal/update/update_test.go](../source/ui-update-update-test.md)
