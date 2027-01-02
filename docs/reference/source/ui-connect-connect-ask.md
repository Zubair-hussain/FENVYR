# ask in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

## Signature

```
func (h *Hub) ask(ctx context.Context, s *Service, t string, emit func(string, any)) (result, error)
```

## Source

```
func (h *Hub) ask(ctx context.Context, s *Service, t string, emit func(string, any)) (result, error) {
	if keys(s) == nil {
		return result{}, fmt.Errorf("%s is not connected yet. Connect it under Plugins in the app window, or with: fenvyr connect %s", s.Title, s.Name)
	}
	r, err := s.run(ctx, h, t, emit)
	if r.Sources == nil {
		r.Sources = []string{}
	}
	r.As = "ask"
	return r, err
}
```

[ui/internal/connect/connect.go, lines 283 to 293](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L283-L293)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
