# TestTheMenuShowsEveryChoiceItHasRoomFor in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestTheMenuShowsEveryChoiceItHasRoomFor(t *testing.T)
```

## Source

```
func TestTheMenuShowsEveryChoiceItHasRoomFor(t *testing.T) {
	m := screen(t, &fake{reply: "{}"})
	m.input.SetValue("/")
	m.layout(true)
	out := ansi.Strip(m.View())
	for _, want := range []string{"/errors", "/fix", "/undo", "/image", "/edit", "/video"} {
		if !strings.Contains(out, want) {
			t.Errorf("%s is missing from\n%s", want, out)
		}
	}
}
```

[ui/internal/tui/tui_test.go, lines 236 to 246](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go#L236-L246)

## See also

- [ui/internal/tui/tui_test.go](../source/ui-tui-tui-test.md)
