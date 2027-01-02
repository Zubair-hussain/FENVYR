# TestTheCloudKeyIsSentButNeverShown in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestTheCloudKeyIsSentButNeverShown(t *testing.T)
```

## Source

```
func TestTheCloudKeyIsSentButNeverShown(t *testing.T) {
	f := &fake{reply: `{"as":"cloud","connected":true,"until":"2027-02-01T10:00:00Z","used":12,"models":[{"name":"cloud/strong","about":"hard problems"}]}`}
	m, key := screen(t, f), "fv_"+strings.Repeat("a", 43)
	enter(m, "/cloud connect https://a.b "+key)
	if f.method != "cloud" || f.params["text"] != "connect https://a.b "+key {
		t.Errorf("ran %q with %v", f.method, f.params)
	}
	if strings.Contains(strings.Join(m.log, "\n")+m.asked+strings.Join(m.history, "\n")+m.View(), key) {
		t.Error("the key is on the screen")
	}
	got := ansi.Strip(render("cloud", json.RawMessage(f.reply), false))
	for _, want := range []string{"until 2027-02-01, 12%", "cloud/strong", "leave this computer"} {
		if !strings.Contains(got, want) {
			t.Errorf("%q is missing in\n%s", want, got)
		}
	}
}
```

[ui/internal/tui/tui_test.go, lines 199 to 215](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go#L199-L215)

## See also

- [ui/internal/tui/tui_test.go](../source/ui-tui-tui-test.md)
