# Connect in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

Connect checks what the user filled in and keeps it on this computer.

## Signature

```
func (h *Hub) Connect(ctx context.Context, s *Service, with map[string]string, tell func(string)) error
```

## Source

```
func (h *Hub) Connect(ctx context.Context, s *Service, with map[string]string, tell func(string)) error {
	for _, f := range s.Fields {
		if with[f.Name] = strings.TrimSpace(with[f.Name]); with[f.Name] == "" {
			return fmt.Errorf("fill in: %s", f.Label)
		}
		if strings.ContainsFunc(with[f.Name], func(r rune) bool { return r <= ' ' || r > '~' }) {
			return fmt.Errorf("%s has a character that does not belong there. Copy it again", f.Label)
		}
	}
	if err := s.connect(ctx, h, with, tell); err != nil {
		return err
	}
	return saveKeys(s, with)
}
```

## Called from

- [ui/internal/connect/cli.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/cli.go)
- [ui/internal/connect/connect.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go)

[ui/internal/connect/connect.go, lines 268 to 281](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L268-L281)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
