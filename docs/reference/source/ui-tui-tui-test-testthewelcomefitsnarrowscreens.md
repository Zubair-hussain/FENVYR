# TestTheWelcomeFitsNarrowScreens in ui/internal/tui/tui_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func TestTheWelcomeFitsNarrowScreens(t *testing.T)
```

## Source

```
func TestTheWelcomeFitsNarrowScreens(t *testing.T) {
	m := screen(t, &fake{reply: "{}"})
	for _, w := range []int{30, 60, 80, 92, 120} {
		m.Update(tea.WindowSizeMsg{Width: w, Height: 40})
		for l := range strings.SplitSeq(ansi.Strip(m.welcome()), "\n") {
			if n := ansi.StringWidth(l); n > w {
				t.Errorf("a line is %d wide on a screen of %d: %q", n, w, l)
			}
		}
		if box := ansi.Strip(m.welcome()); strings.Contains(box, "/video") && !strings.Contains(box, "the fox finds its way home") {
			t.Errorf("the tips are broken at %d:\n%s", w, box)
		}
	}
}
```

[ui/internal/tui/tui_test.go, lines 255 to 268](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go#L255-L268)

## See also

- [ui/internal/tui/tui_test.go](../source/ui-tui-tui-test.md)
