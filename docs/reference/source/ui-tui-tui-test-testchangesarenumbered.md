# TestChangesAreNumbered in ui/internal/tui/tui_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func TestChangesAreNumbered(t *testing.T)
```

## Source

```
func TestChangesAreNumbered(t *testing.T) {
	got, plus, minus := diff("--- a/x\n+++ b/x\n@@ -4,3 +4,3 @@\n a\n-b\n+c\n d\n", 30)
	if plus != 1 || minus != 1 || !strings.Contains(ansi.Strip(got), "    5 - b") || !strings.Contains(ansi.Strip(got), "    5 + c") || !strings.Contains(ansi.Strip(got), "    6   d") {
		t.Errorf("got +%d -%d\n%s", plus, minus, ansi.Strip(got))
	}
}
```

[ui/internal/tui/tui_test.go, lines 248 to 253](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go#L248-L253)

## See also

- [ui/internal/tui/tui_test.go](../source/ui-tui-tui-test.md)
