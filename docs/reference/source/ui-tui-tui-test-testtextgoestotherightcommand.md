# TestTextGoesToTheRightCommand in ui/internal/tui/tui_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func TestTextGoesToTheRightCommand(t *testing.T)
```

## Source

```
func TestTextGoesToTheRightCommand(t *testing.T) {
	for text, want := range map[string]string{
		"where is login checked?":                          "talk",
		"thread 'main' panicked at src/main.rs:4:5:\nboom": "explain",
		"TypeError: x is not a function":                   "explain",
		"/image a red fox":                                 "image",
		"/plugin off review":                               "plugin",
		"/errors":                                          "errors",
		"/fix":                                             "fix",
	} {
		f := &fake{reply: "{}"}
		enter(screen(t, f), text)
		if f.method != want {
			t.Errorf("%q ran %q, want %q", text, f.method, want)
		}
	}
	f := &fake{reply: "{}"}
	enter(screen(t, f), "/fix run go test ./...")
	if f.params["run"] != "go test ./..." {
		t.Errorf("got %v", f.params)
	}
}
```

[ui/internal/tui/tui_test.go, lines 65 to 86](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui_test.go#L65-L86)

## See also

- [ui/internal/tui/tui_test.go](../source/ui-tui-tui-test.md)
