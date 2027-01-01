# hideWindow in ui/internal/engine/window_windows.go

[Documentation](../README.md) · Source reference

## Signature

```
func hideWindow(cmd *exec.Cmd)
```

## Source

```
func hideWindow(cmd *exec.Cmd) {
	cmd.SysProcAttr = &syscall.SysProcAttr{HideWindow: true}
}
```

## Called from

- [ui/internal/engine/engine.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine.go)

[ui/internal/engine/window_windows.go, lines 8 to 10](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/window_windows.go#L8-L10)

## See also

- [ui/internal/engine/window_windows.go](../source/ui-engine-window-windows.md)
