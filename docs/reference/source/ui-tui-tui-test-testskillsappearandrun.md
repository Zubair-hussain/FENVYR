# TestSkillsAppearAndRun in ui/internal/tui/tui_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func TestSkillsAppearAndRun(t *testing.T)
```

## Source

```
func TestSkillsAppearAndRun(t *testing.T) {
	f := &fake{reply: `{"skills":[{"call":"brand-voice","about":"Long"},{"call":"brand","about":"Short"},{"call":"acme:brand","about":"Other"}]}`}
	m := screen(t, f)
	m.Update(m.findSkills())
	m.input.SetValue("/brand")
	if got := m.matches(); len(got) != 2 || got[0].name != "/brand" {
		t.Fatalf("menu shows %v", got)
	}
	for _, name := range []string{"brand", "acme:brand", "acme:other"} {
		enter(m, "/"+name+" a bakery")
		if f.method != "plugin_run" || f.params["command"] != name || f.params["text"] != "a bakery" {
			t.Errorf("ran %q with %v", f.method, f.params)
		}
	}
	enter(m, "/skills landing page")
	if f.method != "skills" || f.params["text"] != "landing page" {
		t.Errorf("ran %q with %v", f.method, f.params)
	}
	got := ansi.Strip(render("skills", json.RawMessage(`{"repos":[{"short":"acme","about":"Tools\u001b[2J","count":3}]}`), false))
	if !strings.Contains(got, "acme") || !strings.Contains(got, "Tools") || strings.Contains(got, "\x1b") {
		t.Errorf("got %q", got)
	}
}
```

[ui/internal/tui/tui_test.go, lines 160 to 182](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go#L160-L182)

## See also

- [ui/internal/tui/tui_test.go](../source/ui-tui-tui-test.md)
