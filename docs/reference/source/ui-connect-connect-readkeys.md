# readKeys in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

## Signature

```
func readKeys() map[string]map[string]string
```

## Source

```
func readKeys() map[string]map[string]string {
	all := map[string]map[string]string{}
	if b, err := os.ReadFile(keysFile()); err == nil {
		_ = json.Unmarshal(b, &all)
	}
	return all
}
```

## Called from

- [ui/internal/connect/connect.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go)

[ui/internal/connect/connect.go, lines 93 to 99](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L93-L99)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
