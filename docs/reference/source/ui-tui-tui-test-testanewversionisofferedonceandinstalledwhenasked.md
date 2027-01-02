# TestANewVersionIsOfferedOnceAndInstalledWhenAsked in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestANewVersionIsOfferedOnceAndInstalledWhenAsked(t *testing.T)
```

## Source

```
func TestANewVersionIsOfferedOnceAndInstalledWhenAsked(t *testing.T) {
	u := &updater{state: update.State{Current: "0.1.2", Latest: "0.1.3", Newer: true, Can: true}}
	m := screen(t, &fake{reply: "{}"})
	m.up = u
	m.Update(m.findUpdate())
	m.Update(m.findUpdate())
	if n := strings.Count(ansi.Strip(strings.Join(m.log, "\n")), "Fenvyr 0.1.3 is ready. Type /update"); n != 1 || u.installed {
		t.Errorf("offered %d times, installed %v", n, u.installed)
	}
	finish := func() {
		m.input.SetValue("/update")
		_, c := m.Update(tea.KeyMsg{Type: tea.KeyEnter})
		for _, c := range c().(tea.BatchMsg) {
			if msg, ok := c().(updatedMsg); ok {
				m.Update(msg)
			}
		}
	}
	u.err = errors.New("no internet")
	if finish(); m.again || m.busy != "" || !strings.Contains(ansi.Strip(strings.Join(m.log, "\n")), "no internet") {
		t.Error("a failed update was not reported")
	}
	u.err = nil
	if finish(); !m.again {
		t.Error("the new version is not started")
	}
}
```

[ui/internal/tui/tui_test.go, lines 282 to 308](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go#L282-L308)

## See also

- [ui/internal/tui/tui_test.go](../source/ui-tui-tui-test.md)
