# handle in ui/internal/engine/engine.go

[Documentation](../README.md) · Source reference

## Signature

```
func (c *Client) handle(line []byte)
```

## Source

```
func (c *Client) handle(line []byte) {
	var m message
	if json.Unmarshal(line, &m) != nil || m.ID == nil {
		return
	}
	c.mu.Lock()
	w := c.waiting[*m.ID]
	if w != nil && m.Event == "" {
		delete(c.waiting, *m.ID)
	}
	c.mu.Unlock()
	switch {
	case w == nil:
	case m.Event != "":
		if w.onEvent != nil {
			w.onEvent(Event{m.Event, m.Data})
		}
	case m.Error != "":
		w.done <- reply{err: errors.New(m.Error)}
	default:
		w.done <- reply{result: m.Result}
	}
}
```

## Called from

- [ui/internal/engine/engine.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine.go)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)

[ui/internal/engine/engine.go, lines 134 to 156](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine.go#L134-L156)

## See also

- [ui/internal/engine/engine.go](../source/ui-engine-engine.md)
