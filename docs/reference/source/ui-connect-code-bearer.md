# bearer in ui/internal/connect/code.go

[Documentation](../README.md) · Source reference

bearer is the header that Go itself drops when an answer leads to another site.

## Signature

```
func bearer(key string) map[string]string
```

## Source

```
func bearer(key string) map[string]string { return map[string]string{"Authorization": "Bearer " + key} }
```

## Called from

- [ui/internal/connect/canva.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/canva.go)
- [ui/internal/connect/code.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go)
- [ui/internal/connect/models.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go)
- [ui/internal/connect/notion.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/notion.go)
- [ui/internal/connect/slack.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/slack.go)

[ui/internal/connect/code.go, lines 42 to 42](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go#L42-L42)

## See also

- [ui/internal/connect/code.go](../source/ui-connect-code.md)
