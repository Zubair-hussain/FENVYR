# TestTheWatchdogShowsEveryCircuit in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestTheWatchdogShowsEveryCircuit(t *testing.T)
```

## Source

```
func TestTheWatchdogShowsEveryCircuit(t *testing.T) {
	f := &fake{reply: `{"as":"watchdog","circuits":[{"name":"heat","state":"slow","says":"graphics card 82 °C"},{"name":"battery","state":"not_measured","says":"no\u001b[2J battery"}],"limits":{"cpu":80,"gpu":70,"heat":75},"log":"watchdog.log"}`}
	m := screen(t, f)
	enter(m, "/watchdog gpu 70")
	if f.method != "watchdog" || f.params["text"] != "gpu 70" {
		t.Errorf("ran %q with %v", f.method, f.params)
	}
	got := ansi.Strip(render("watchdog", json.RawMessage(f.reply), false))
	for _, want := range []string{"heat", "graphics card 82 °C", "no battery", "processor 80%, graphics card 70%, heat 75 °C", "watchdog.log"} {
		if !strings.Contains(got, want) {
			t.Errorf("%q is missing in\n%s", want, got)
		}
	}
}
```

[ui/internal/tui/tui_test.go, lines 184 to 197](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go#L184-L197)

## See also

- [ui/internal/tui/tui_test.go](../source/ui-tui-tui-test.md)
