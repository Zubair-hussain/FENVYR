# read in ui/internal/engine/engine.go

[Documentation](../README.md) · Source reference

## Signature

```
func (c *Client) read(r io.Reader)
```

## Source

```
func (c *Client) read(r io.Reader) {
	br := bufio.NewReaderSize(r, 1<<20)
	for {
		line, err := br.ReadBytes('\n')
		if len(line) > 0 {
			c.handle(line)
		}
		if err != nil {
			break
		}
	}
	_ = c.cmd.Wait()
	c.mu.Lock()
	defer c.mu.Unlock()
	c.dead = errors.New("the engine has stopped. Restart Fenvyr")
	for id, w := range c.waiting {
		w.done <- reply{err: c.dead}
		delete(c.waiting, id)
	}
}
```

[ui/internal/engine/engine.go, lines 113 to 132](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine.go#L113-L132)

## See also

- [ui/internal/engine/engine.go](../source/ui-engine-engine.md)
