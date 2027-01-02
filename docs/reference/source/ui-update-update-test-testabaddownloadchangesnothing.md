# TestABadDownloadChangesNothing in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestABadDownloadChangesNothing(t *testing.T)
```

## Source

```
func TestABadDownloadChangesNothing(t *testing.T) {
	missing, outside := whole(), whole()
	delete(missing, exe("fenvyr-engine"))
	outside["../../evil"] = "evil"
	for name, c := range map[string]struct {
		data []byte
		sum  string
	}{
		"wrong hash": {pack(t, whole()), strings.Repeat("0", 64)}, "not an archive": {[]byte("hello"), ""},
		"not complete": {pack(t, missing), ""}, "leads outside": {pack(t, outside), ""},
	} {
		t.Run(name, func(t *testing.T) {
			app := folder(t)
			releases(t, c.data, c.sum)
			if install(context.Background(), Releases+"/download/v9.0.0/", app) == nil {
				t.Error("it was installed")
			}
			if read(app, exe("fenvyr")) != "old" || read(app, "plugins/gone.json") != "old" {
				t.Error("the old version was changed")
			}
			if left, _ := filepath.Glob(filepath.Join(filepath.Dir(app), "app.*")); len(left) != 0 {
				t.Error("left behind:", left)
			}
			if _, err := os.Stat(filepath.Join(filepath.Dir(filepath.Dir(app)), "evil")); err == nil {
				t.Error("a file was written outside")
			}
		})
	}
}
```

[ui/internal/update/update_test.go, lines 142 to 170](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go#L142-L170)

## See also

- [ui/internal/update/update_test.go](../source/ui-update-update-test.md)
