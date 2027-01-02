# saveKeys in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

## Signature

```
func saveKeys(s *Service, k map[string]string) error
```

## Source

```
func saveKeys(s *Service, k map[string]string) error {
	keysMu.Lock()
	defer keysMu.Unlock()
	all := readKeys()
	if k == nil {
		delete(all, s.Name)
	} else {
		all[s.Name] = k
	}
	return home.Write(keysFile(), all)
}
```

## Called from

- [ui/internal/connect/canva.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/canva.go)
- [ui/internal/connect/cli.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/cli.go)
- [ui/internal/connect/connect.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go)
- [ui/internal/connect/connect_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go)

[ui/internal/connect/connect.go, lines 114 to 124](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L114-L124)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
