# TestClaudeAnswers in ui/internal/connect/connect_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func TestClaudeAnswers(t *testing.T)
```

## Source

```
func TestClaudeAnswers(t *testing.T) {
	var body string
	h, _, _ := services(t, map[string]http.HandlerFunc{
		"GET /claude/v1/models": func(w http.ResponseWriter, r *http.Request) {
			if r.Header.Get("Authorization") != "Bearer good" {
				refuse(401, `{"type":"error","error":{"type":"authentication_error","message":"invalid key"}}`)(w, r)
				return
			}
			say(`{"data":[],"has_more":false}`)(w, r)
		},
		"POST /claude/v1/messages": sent(&body, claudeEvents("Hello.", "end_turn")),
	})
	if err := join(h, "claude", map[string]any{"key": "bad"}); err == nil || !strings.Contains(err.Error(), "did not accept the key") {
		t.Error(err)
	}
	if err := join(h, "claude", map[string]any{"key": "good"}); err != nil {
		t.Fatal(err)
	}
	r, streamed, err := run(h, "claude", "hi")
	if err != nil || r.Answer != "Hello." || streamed != "Hello." || r.Usage["model"] != "claude-test, online" {
		t.Fatalf("%+v %q %v", r, streamed, err)
	}
	if !strings.Contains(body, `"claude-opus-5-6"`) || !strings.Contains(body, `"stream":true`) {
		t.Error(body)
	}
	if _, _, err := run(h, "claude", "more"); err != nil || !strings.Contains(body, "Hello.") {
		t.Error("the conversation was forgotten", err)
	}
}
```

[ui/internal/connect/connect_test.go, lines 251 to 279](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go#L251-L279)

## See also

- [ui/internal/connect/connect_test.go](../source/ui-connect-connect-test.md)
