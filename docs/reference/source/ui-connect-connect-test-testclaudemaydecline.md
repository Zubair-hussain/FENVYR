# TestClaudeMayDecline in ui/internal/connect/connect_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func TestClaudeMayDecline(t *testing.T)
```

## Source

```
func TestClaudeMayDecline(t *testing.T) {
	h, _, _ := services(t, map[string]http.HandlerFunc{"POST /claude/v1/messages": claudeEvents("", "refusal")})
	t.Setenv("ANTHROPIC_API_KEY", "k")
	if _, _, err := run(h, "claude", "hi"); err == nil || !strings.Contains(err.Error(), "declined") {
		t.Error(err)
	}
}
```

[ui/internal/connect/connect_test.go, lines 281 to 287](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go#L281-L287)

## See also

- [ui/internal/connect/connect_test.go](../source/ui-connect-connect-test.md)
