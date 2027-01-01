# startCommand in ui/internal/engine/engine.go

[Documentation](../README.md) · Source reference

## Signature

```
func startCommand(cmd *exec.Cmd) (*Client, error)
```

## Source

```
func startCommand(cmd *exec.Cmd) (*Client, error) {
	hideWindow(cmd)
	in, err := cmd.StdinPipe()
	if err != nil {
		return nil, err
	}
	out, err := cmd.StdoutPipe()
	if err != nil {
		return nil, err
	}
	if err := cmd.Start(); err != nil {
		return nil, fmt.Errorf("cannot start the engine: %w", err)
	}
	c := &Client{cmd: cmd, in: in, waiting: map[int]*call{}}
	go c.read(out)
	return c, nil
}
```

## Called from

- [ui/internal/engine/engine.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine.go)
- [ui/internal/engine/engine_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine_test.go)

[ui/internal/engine/engine.go, lines 95 to 111](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine.go#L95-L111)

## See also

- [ui/internal/engine/engine.go](../source/ui-engine-engine.md)
