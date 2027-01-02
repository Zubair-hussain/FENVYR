# TestAProgramThatRunsCanBeReplaced in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestAProgramThatRunsCanBeReplaced(t *testing.T)
```

## Source

```
func TestAProgramThatRunsCanBeReplaced(t *testing.T) {
	app := folder(t)
	me, err := os.ReadFile(os.Args[0])
	if err != nil {
		t.Fatal(err)
	}
	running := filepath.Join(app, exe("fenvyr"))
	if err := os.WriteFile(running, me, 0o755); err != nil {
		t.Fatal(err)
	}
	cmd := exec.Command(running, "-test.run=^TestHelper$")
	cmd.Env = append(os.Environ(), "FENVYR_TEST_WAIT=1")
	if err := cmd.Start(); err != nil {
		t.Fatal(err)
	}
	releases(t, pack(t, whole()), "")
	err = install(context.Background(), Releases+"/download/v9.0.0/", app)
	got := read(app, exe("fenvyr"))
	_ = cmd.Process.Kill()
	_ = cmd.Wait()
	if err != nil || got != "new" {
		t.Fatal(got, err)
	}
	Clean()
	if left, _ := filepath.Glob(filepath.Join(filepath.Dir(app), "app.old-*")); len(left) != 0 {
		t.Error("the old version is still there:", left)
	}
}
```

[ui/internal/update/update_test.go, lines 200 to 227](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go#L200-L227)

## See also

- [ui/internal/update/update_test.go](../source/ui-update-update-test.md)
