# TestConnectorsAreCommandsInTheTerminal in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestConnectorsAreCommandsInTheTerminal(t *testing.T)
```

## Source

```
func TestConnectorsAreCommandsInTheTerminal(t *testing.T) {
	f := &fake{reply: `{"answer":"Hello.","as":"ask","usage":{"model":"gpt-test, online"}}`}
	m := screen(t, f)
	enter(m, "/openai hi there")
	if f.method != "plugin_run" || f.params["command"] != "openai" || f.params["text"] != "hi there" {
		t.Errorf("%s %v", f.method, f.params)
	}
	if got := ansi.Strip(strings.Join(m.log, "\n")); !strings.Contains(got, "Answered by gpt-test, online") {
		t.Error(got)
	}
	f.method = ""
	if enter(m, "/nonsense"); f.method != "" {
		t.Error("an unknown command was sent")
	}
}
```

[ui/internal/tui/tui_test.go, lines 310 to 324](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go#L310-L324)

## See also

- [ui/internal/tui/tui_test.go](../source/ui-tui-tui-test.md)
