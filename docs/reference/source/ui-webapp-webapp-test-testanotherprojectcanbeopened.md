# TestAnotherProjectCanBeOpened in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestAnotherProjectCanBeOpened(t *testing.T)
```

## Source

```
func TestAnotherProjectCanBeOpened(t *testing.T) {
	t.Setenv("FENVYR_HOME", t.TempDir())
	dir, next := t.TempDir(), &fake{}
	a := New(&fake{}, ".", func(string) (Engine, error) { return next, nil })
	b, _ := json.Marshal(map[string]string{"path": dir})
	if w := ask(a, "POST", "/api/open", string(b)); w.Code != 204 {
		t.Fatal(w.Code, w.Body)
	}
	if e, root := a.now(); e != next || root != dir {
		t.Error("the project did not change")
	}
	for _, p := range []string{"shop", filepath.Join(dir, "missing")} {
		b, _ := json.Marshal(map[string]string{"path": p})
		if w := ask(a, "POST", "/api/open", string(b)); w.Code == 204 {
			t.Errorf("%s was opened", p)
		}
	}
}
```

[ui/internal/webapp/webapp_test.go, lines 195 to 212](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp_test.go#L195-L212)

## See also

- [ui/internal/webapp/webapp_test.go](../source/ui-webapp-webapp-test.md)
