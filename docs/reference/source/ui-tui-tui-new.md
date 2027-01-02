# New in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

## Signature

```
func New(e Engine, root string) *Model
```

## Source

```
func New(e Engine, root string) *Model {
	in := textarea.New()
	in.Placeholder = "Ask anything, or describe a picture or a video"
	in.ShowLineNumbers = false
	in.SetPromptFunc(2, func(line int) string {
		if line == 0 {
			return "❯ "
		}
		return "  "
	})
	in.CharLimit = 0
	in.SetHeight(1)
	in.FocusedStyle.CursorLine = lipgloss.NewStyle()
	in.FocusedStyle.Prompt = lipgloss.NewStyle().Foreground(accent)
	in.KeyMap.InsertNewline.SetKeys("alt+enter", "ctrl+j")
	in.Focus()
	return &Model{engine: e, root: root, input: in, spin: spinner.New(spinner.WithSpinner(spinner.Spinner{Frames: []string{"·", "◇", "◈", "◆", "◈", "◇"}, FPS: time.Second / 7}), spinner.WithStyle(lipgloss.NewStyle().Foreground(accent)))}
}
```

[ui/internal/tui/tui.go, lines 113 to 130](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L113-L130)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
