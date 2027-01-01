# send in ui/internal/engine/engine.go

[Documentation](../README.md) · Source reference

## Signature

```
func (c *Client) send(v any) error
```

## Source

```
func (c *Client) send(v any) error {
	b, err := json.Marshal(v)
	if err != nil {
		return err
	}
	c.writeMu.Lock()
	defer c.writeMu.Unlock()
	_, err = c.in.Write(append(b, '\n'))
	return err
}
```

[ui/internal/engine/engine.go, lines 191 to 200](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine.go#L191-L200)

## See also

- [ui/internal/engine/engine.go](../source/ui-engine-engine.md)
