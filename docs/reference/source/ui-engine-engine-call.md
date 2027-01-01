# Call in ui/internal/engine/engine.go

[Documentation](../README.md) · Source reference

Call runs one engine method and waits for its result.

## Signature

```
func (c *Client) Call(method string, params map[string]any, onEvent func(Event)) (json.RawMessage, error)
```

## Source

```
func (c *Client) Call(method string, params map[string]any, onEvent func(Event)) (json.RawMessage, error) {
	c.mu.Lock()
	if c.dead != nil {
		c.mu.Unlock()
		return nil, c.dead
	}
	c.next++
	id := c.next
	w := &call{onEvent: onEvent, done: make(chan reply, 1)}
	c.waiting[id] = w
	c.mu.Unlock()
	if params == nil {
		params = map[string]any{}
	}
	if err := c.send(map[string]any{"id": id, "method": method, "params": params}); err != nil {
		c.mu.Lock()
		delete(c.waiting, id)
		c.mu.Unlock()
		return nil, fmt.Errorf("the engine is not answering: %w", err)
	}
	r := <-w.done
	return r.result, r.err
}
```

[ui/internal/engine/engine.go, lines 159 to 181](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine.go#L159-L181)

## See also

- [ui/internal/engine/engine.go](../source/ui-engine-engine.md)
