# Start in ui/internal/update/update.go

[Documentation](../README.md) · Source reference

Start runs the version that is now installed and waits for it, so the terminal stays with it. Values in more are added to its environment.

## Signature

```
func Start(args []string, more ...string) error
```

## Source

```
func Start(args []string, more ...string) error {
	exe := "fenvyr"
	if runtime.GOOS == "windows" {
		exe += ".exe"
	}
	cmd := exec.Command(filepath.Join(appDir(), exe), args...)
	cmd.Stdin, cmd.Stdout, cmd.Stderr = os.Stdin, os.Stdout, os.Stderr
	cmd.Env = append(os.Environ(), more...)
	return cmd.Run()
}
```

## Called from

- [ui/internal/browser/browser.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go)
- [ui/internal/engine/engine.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine.go)
- [ui/internal/tui/record_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/record_test.go)
- [ui/internal/update/update_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go)
- [ui/main.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go)

[ui/internal/update/update.go, lines 387 to 396](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go#L387-L396)

## See also

- [ui/internal/update/update.go](../source/ui-update-update.md)
