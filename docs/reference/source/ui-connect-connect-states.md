# states in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

## Signature

```
func states() []state
```

## Source

```
func states() []state {
	out := []state{}
	for _, s := range Services {
		st := state{Service: s, Command: s.Name, On: keys(s) != nil}
		keysMu.Lock()
		if st.On && len(readKeys()[s.Name]) == 0 {
			st.From = s.env
		}
		keysMu.Unlock()
		out = append(out, st)
	}
	return out
}
```

## Called from

- [ui/internal/connect/cli.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/cli.go)
- [ui/internal/connect/connect.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go)
- [ui/internal/connect/connect_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go)

[ui/internal/connect/connect.go, lines 177 to 189](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L177-L189)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
