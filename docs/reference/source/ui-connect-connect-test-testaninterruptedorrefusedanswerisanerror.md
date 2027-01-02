# TestAnInterruptedOrRefusedAnswerIsAnError in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestAnInterruptedOrRefusedAnswerIsAnError(t *testing.T)
```

## Source

```
func TestAnInterruptedOrRefusedAnswerIsAnError(t *testing.T) {
	for what, f := range map[string]http.HandlerFunc{
		"was interrupted":    events(`{"type":"response.output_text.delta","delta":"half"}`),
		"too busy":           events(`{"type":"response.failed","response":{"error":{"message":"too busy"}}}`),
		"declined":           events(`{"type":"response.refusal.delta","delta":"no"}`, `{"type":"response.completed"}`),
		"no credit left":     refuse(429, `{"error":{"message":"quota"}}`),
		"did not accept the": refuse(401, `{}`),
	} {
		t.Run(what, func(t *testing.T) {
			h, _, _ := services(t, map[string]http.HandlerFunc{"POST /openai/responses": f})
			t.Setenv("OPENAI_API_KEY", "k")
			if _, _, err := run(h, "openai", "hello"); err == nil || !strings.Contains(err.Error(), what) {
				t.Error(err)
			}
		})
	}
}
```

[ui/internal/connect/connect_test.go, lines 223 to 239](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go#L223-L239)

## See also

- [ui/internal/connect/connect_test.go](../source/ui-connect-connect-test.md)
