# commands in ui/internal/tui/tui.go

[Documentation](../README.md) · Source reference

commands lists the built-in commands and the ones plugins add.

## Signature

```
func (m *Model) commands() []command
```

## Source

```
func (m *Model) commands() []command {
	return append(commands[:len(commands):len(commands)], m.plugins...)
}
```

## Called from

- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)

[ui/internal/tui/tui.go, lines 504 to 506](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go#L504-L506)

## See also

- [ui/internal/tui/tui.go](../source/ui-tui-tui.md)
