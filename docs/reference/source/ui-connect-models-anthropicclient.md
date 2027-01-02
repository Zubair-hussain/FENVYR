# anthropicClient in ui/internal/connect/models.go

[Documentation](../README.md) · Source reference

## Signature

```
func anthropicClient(key string) anthropic.Client
```

## Source

```
func anthropicClient(key string) anthropic.Client {
	return anthropic.NewClient(append([]option.RequestOption{option.WithoutEnvironmentDefaults(), option.WithAPIKey(key)}, claudeOptions...)...)
}
```

## Called from

- [ui/internal/connect/models.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go)

[ui/internal/connect/models.go, lines 45 to 47](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go#L45-L47)

## See also

- [ui/internal/connect/models.go](../source/ui-connect-models.md)
