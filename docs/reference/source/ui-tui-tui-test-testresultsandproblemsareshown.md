# TestResultsAndProblemsAreShown in ui/internal/tui/tui_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func TestResultsAndProblemsAreShown(t *testing.T)
```

## Source

```
func TestResultsAndProblemsAreShown(t *testing.T) {
	f := &fake{reply: `{"diagnostics":[{"file":"a.go","line":3,"col":1,"severity":"error","message":"undefined: x"}],"ran":["go in ."],"skipped":["tsc: missing"]}`}
	m := screen(t, f)
	enter(m, "/errors")
	out := ansi.Strip(m.View())
	for _, want := range []string{"a.go:3", "undefined: x", "1 error, 0 warnings", "not checked tsc: missing", "/trust"} {
		if !strings.Contains(out, want) {
			t.Errorf("%q is missing from\n%s", want, out)
		}
	}
	f.err = errors.New("disk full")
	enter(m, "/index")
	if !strings.Contains(ansi.Strip(m.View()), "disk full") {
		t.Error("the error is not shown")
	}
}
```

[ui/internal/tui/tui_test.go, lines 88 to 103](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go#L88-L103)

## See also

- [ui/internal/tui/tui_test.go](../source/ui-tui-tui-test.md)
