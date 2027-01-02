# reason in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

reason finds the explanation in an error, wherever a service puts it.

## Signature

```
func reason(b []byte) string
```

## Source

```
func reason(b []byte) string {
	var v struct {
		Error            any    `json:"error"`
		ErrorDescription string `json:"error_description"`
		Err              string `json:"err"`
		Message          string `json:"message"`
	}
	_ = json.Unmarshal(b, &v)
	if m, ok := v.Error.(map[string]any); ok {
		if s, ok := m["message"].(string); ok {
			return s
		}
	}
	s, _ := v.Error.(string)
	for _, x := range []string{v.ErrorDescription, v.Message, v.Err, s} {
		if x != "" {
			return x
		}
	}
	return ""
}
```

## Called from

- [ui/internal/connect/connect.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go)

[ui/internal/connect/connect.go, lines 410 to 430](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L410-L430)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
