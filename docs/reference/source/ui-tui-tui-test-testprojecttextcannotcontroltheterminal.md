# TestProjectTextCannotControlTheTerminal in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestProjectTextCannotControlTheTerminal(t *testing.T)
```

## Source

```
func TestProjectTextCannotControlTheTerminal(t *testing.T) {
	got := clean("a\x1b[2Jb\x1b]0;owned\x07c\x07\rd\te")
	if got != "abcd    e" {
		t.Errorf("got %q", got)
	}
}
```

[ui/internal/tui/tui_test.go, lines 134 to 139](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go#L134-L139)

## See also

- [ui/internal/tui/tui_test.go](../source/ui-tui-tui-test.md)
