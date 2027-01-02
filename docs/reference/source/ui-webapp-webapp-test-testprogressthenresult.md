# TestProgressThenResult in ui/internal/webapp/webapp_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func TestProgressThenResult(t *testing.T)
```

## Source

```
func TestProgressThenResult(t *testing.T) {
	got := strings.Split(strings.TrimSpace(post(&fake{}, "127.0.0.1:9", "secret", `{"method":"index"}`).Body.String()), "\n")
	if len(got) != 2 || !strings.Contains(got[0], "reading") || !strings.Contains(got[1], `"result"`) {
		t.Errorf("got %q", got)
	}
}
```

[ui/internal/webapp/webapp_test.go, lines 118 to 123](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp_test.go#L118-L123)

## See also

- [ui/internal/webapp/webapp_test.go](../source/ui-webapp-webapp-test.md)
