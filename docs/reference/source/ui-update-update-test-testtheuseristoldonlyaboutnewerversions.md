# TestTheUserIsToldOnlyAboutNewerVersions in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestTheUserIsToldOnlyAboutNewerVersions(t *testing.T)
```

## Source

```
func TestTheUserIsToldOnlyAboutNewerVersions(t *testing.T) {
	folder(t)
	releases(t, nil, "")
	// This test does not run from the app folder, like a copy built from source.
	source := Updater{current: "0.1.2"}
	if s, err := source.Check(context.Background()); err != nil || s.Newer || s.Can || s.Latest != "9.0.0" {
		t.Errorf("%+v %v", s, err)
	}
	if _, err := source.Install(context.Background()); err != ErrSource {
		t.Error("a copy built from source was replaced", err)
	}
	old := appDir
	appDir = self
	defer func() { appDir = old }()
	for current, want := range map[string]bool{"0.1.2": true, "9.0.0": false, "10.0.0": false} {
		u := Updater{current: current}
		s, err := u.Check(context.Background())
		if err != nil || s.Newer != want || s.Latest != "9.0.0" || !s.Can {
			t.Errorf("%s: %+v %v", current, s, err)
		}
	}
	t.Setenv("FENVYR_NO_UPDATE", "1")
	Releases = "http://127.0.0.1:1"
	u := Updater{current: "0.1.2"}
	if s, err := u.Check(context.Background()); err != nil || s.Newer {
		t.Error("it looked although it is switched off", s, err)
	}
	t.Setenv("FENVYR_NO_UPDATE", "")
	if s, err := u.Check(context.Background()); err == nil || s.Newer {
		t.Error("no internet must not look like a new version", s)
	}
}
```

[ui/internal/update/update_test.go, lines 229 to 260](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go#L229-L260)

## See also

- [ui/internal/update/update_test.go](../source/ui-update-update-test.md)
