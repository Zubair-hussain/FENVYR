# TestOnlyNamedFilesAreSentToOpenAI in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestOnlyNamedFilesAreSentToOpenAI(t *testing.T)
```

## Source

```
func TestOnlyNamedFilesAreSentToOpenAI(t *testing.T) {
	var body string
	h, _, root := services(t, map[string]http.HandlerFunc{"POST /openai/responses": sent(&body, events(
		`{"type":"response.created","response":{"model":"gpt-test"}}`,
		`{"type":"response.output_text.delta","delta":"It "}`, `{"type":"response.output_text.delta","delta":"adds."}`,
		`{"type":"response.completed","response":{"model":"gpt-test"}}`))})
	t.Setenv("OPENAI_API_KEY", "k")
	_ = os.WriteFile(filepath.Join(root, "sum.go"), []byte("func sum()"), 0o644)
	_ = os.WriteFile(filepath.Join(root, "other.go"), []byte("func other()"), 0o644)
	r, streamed, err := run(h, "openai", "What does @sum.go do?")
	if err != nil || r.Answer != "It adds." || streamed != r.Answer || len(r.Sources) != 1 || r.Usage["model"] != "gpt-test, online" {
		t.Fatalf("%+v %q %v", r, streamed, err)
	}
	if !strings.Contains(body, "func sum()") || strings.Contains(body, "func other()") || !strings.Contains(body, `"store":false`) {
		t.Error(body)
	}
	if _, _, err = run(h, "openai", "And now?"); err != nil || !strings.Contains(body, "It adds.") {
		t.Error("the conversation was forgotten", err)
	}
	_, _ = h.Call("new", nil, nil)
	if _, _, err = run(h, "openai", "And now?"); err != nil || strings.Contains(body, "It adds.") {
		t.Error("a new chat still holds the old one", err)
	}
}
```

[ui/internal/connect/connect_test.go, lines 181 to 204](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go#L181-L204)

## See also

- [ui/internal/connect/connect_test.go](../source/ui-connect-connect-test.md)
