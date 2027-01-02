# folder in ui/internal/update/update_test.go

[Documentation](../README.md) · Source reference

folder is an installed version 1, with a program in it that can run.

## Signature

```
func folder(t *testing.T) string
```

## Source

```
func folder(t *testing.T) string {
	t.Helper()
	home := t.TempDir()
	t.Setenv("FENVYR_HOME", home)
	app := filepath.Join(home, "app")
	_ = os.MkdirAll(filepath.Join(app, "plugins"), 0o755)
	for n, s := range map[string]string{exe("fenvyr"): "old", exe("fenvyr-engine"): "old", "plugins/gone.json": "old"} {
		if err := os.WriteFile(filepath.Join(app, filepath.FromSlash(n)), []byte(s), 0o755); err != nil {
			t.Fatal(err)
		}
	}
	return app
}
```

## Called from

- [ui/internal/update/update_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go)

[ui/internal/update/update_test.go, lines 100 to 112](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go#L100-L112)

## See also

- [ui/internal/update/update_test.go](../source/ui-update-update-test.md)
