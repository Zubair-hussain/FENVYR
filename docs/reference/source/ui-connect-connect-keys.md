# keys in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

keys returns what is saved for a service, or the key from its variable.

## Signature

```
func keys(s *Service) map[string]string
```

## Source

```
func keys(s *Service) map[string]string {
	keysMu.Lock()
	defer keysMu.Unlock()
	if k := readKeys()[s.Name]; len(k) > 0 {
		return k
	}
	if v := strings.TrimSpace(os.Getenv(s.env)); s.env != "" && v != "" {
		return map[string]string{"key": v}
	}
	return nil
}
```

[ui/internal/connect/connect.go, lines 102 to 112](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L102-L112)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
