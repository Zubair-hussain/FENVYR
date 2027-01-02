# allowed in ui/internal/webapp/webapp.go

[Documentation](../README.md) · Source reference

## Signature

```
func allowed(method string, params map[string]any) bool
```

## Source

```
func allowed(method string, params map[string]any) bool {
	if method == "plugin" {
		t, _ := params["text"].(string)
		return strings.HasPrefix(t, "on ") || strings.HasPrefix(t, "off ")
	}
	return methods[method]
}
```

## Called from

- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)

[ui/internal/webapp/webapp.go, lines 104 to 110](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go#L104-L110)

## See also

- [ui/internal/webapp/webapp.go](../source/ui-webapp-webapp.md)
