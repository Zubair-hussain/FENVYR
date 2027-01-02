# do in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

do runs one piece of work that Cancel can stop.

## Signature

```
func (h *Hub) do(work func(context.Context) (any, error)) (json.RawMessage, error)
```

## Source

```
func (h *Hub) do(work func(context.Context) (any, error)) (json.RawMessage, error) {
	ctx, stop := context.WithCancel(context.Background())
	h.mu.Lock()
	h.cancel = stop
	h.mu.Unlock()
	defer func() {
		h.mu.Lock()
		h.cancel = nil
		h.mu.Unlock()
		stop()
	}()
	v, err := work(ctx)
	if ctx.Err() != nil {
		return nil, errors.New("stopped")
	}
	if err != nil {
		return nil, err
	}
	return json.Marshal(v)
}
```

[ui/internal/connect/connect.go, lines 246 to 265](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L246-L265)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
