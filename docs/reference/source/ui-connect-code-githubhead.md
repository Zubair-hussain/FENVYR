# githubHead in ui/internal/connect/code.go

[Documentation](../README.md) · Source reference

## Signature

```
func githubHead(key string) map[string]string
```

## Source

```
func githubHead(key string) map[string]string {
	h := bearer(key)
	h["Accept"], h["X-GitHub-Api-Version"] = "application/vnd.github+json", "2026-03-10"
	return h
}
```

## Called from

- [ui/internal/connect/code.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go)

[ui/internal/connect/code.go, lines 44 to 48](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go#L44-L48)

## See also

- [ui/internal/connect/code.go](../source/ui-connect-code.md)
