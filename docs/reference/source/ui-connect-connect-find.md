# Find in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

Find returns the connector with this name, or nil.

## Signature

```
func Find(name string) *Service
```

## Source

```
func Find(name string) *Service {
	for _, s := range Services {
		if s.Name == name {
			return s
		}
	}
	return nil
}
```

[ui/internal/connect/connect.go, lines 78 to 85](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L78-L85)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
