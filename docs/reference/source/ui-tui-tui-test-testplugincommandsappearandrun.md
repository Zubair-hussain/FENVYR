# TestPluginCommandsAppearAndRun in ui/internal/tui/tui_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func TestPluginCommandsAppearAndRun(t *testing.T)
```

## Source

```
func TestPluginCommandsAppearAndRun(t *testing.T) {
	f := &fake{reply: `{"plugins":[{"name":"sightaud","command":"sightaud","args":"[path]","about":"Audit","on":true},{"name":"x","command":"hidden","on":false}]}`}
	m := screen(t, f)
	m.Update(m.findPlugins())
	m.input.SetValue("/sig")
	if got := m.matches(); len(got) != 1 || got[0].name != "/sightaud" {
		t.Fatalf("menu shows %v", got)
	}
	enter(m, "/sightaud src")
	if f.method != "plugin_run" || f.params["command"] != "sightaud" || f.params["text"] != "src" {
		t.Errorf("ran %q with %v", f.method, f.params)
	}
	f.method = ""
	enter(m, "/hidden")
	if f.method != "" {
		t.Errorf("a plugin that is off was run")
	}
}
```

[ui/internal/tui/tui_test.go, lines 141 to 158](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go#L141-L158)

## See also

- [ui/internal/tui/tui_test.go](../source/ui-tui-tui-test.md)
