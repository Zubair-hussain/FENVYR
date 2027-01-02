# Start in ui/internal/engine/engine.go

[Documentation](../README.md) · Source reference

Start runs the engine for one project folder.

## Signature

```
func Start(root string) (*Client, error)
```

## Source

```
func Start(root string) (*Client, error) {
	path, err := Path()
	if err != nil {
		return nil, err
	}
	return startCommand(exec.Command(path, "--root", root, "serve"))
}
```

## Called from

- [ui/internal/browser/browser.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go)
- [ui/internal/engine/engine.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine.go)
- [ui/internal/tui/record_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/record_test.go)
- [ui/internal/update/update_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go)
- [ui/main.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go)

[ui/internal/engine/engine.go, lines 87 to 93](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine.go#L87-L93)

## See also

- [ui/internal/engine/engine.go](../source/ui-engine-engine.md)
