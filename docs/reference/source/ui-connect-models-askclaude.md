# askClaude in ui/internal/connect/models.go

[Documentation](../README.md) · Source reference

## Signature

```
func askClaude(ctx context.Context, h *Hub, text string, emit func(string, any)) (result, error)
```

## Source

```
func askClaude(ctx context.Context, h *Hub, text string, emit func(string, any)) (result, error) {
	question, files, err := h.attach(text)
	if err != nil || text == "" {
		return result{}, orEmpty(err)
	}
	model := chosen("FENVYR_CLAUDE_MODEL", "claude-opus-5-6")
	var messages []anthropic.BetaMessageParam
	for _, t := range append(h.talk("claude"), turn{true, question}) {
		if t.me {
			messages = append(messages, anthropic.NewBetaUserMessage(anthropic.NewBetaTextBlock(t.text)))
		} else {
			messages = append(messages, anthropic.BetaMessageParam{OfAssistant: &anthropic.BetaAssistantMessageParam{Content: []anthropic.BetaContentBlockParamUnion{anthropic.NewBetaTextBlock(t.text)}}})
		}
	}
	emit("progress", "asking "+model)
	c := anthropicClient(keys(claude)["key"])
	stream := c.Beta.Messages.NewStreaming(ctx, anthropic.BetaMessageNewParams{
		Model: model, MaxTokens: 64000, Messages: messages,
		System:       []anthropic.BetaTextBlockParam{{Text: manner}},
		OutputConfig: anthropic.BetaOutputConfigParam{Effort: anthropic.BetaOutputConfigEffortMedium},
		// When a request is declined, another Claude model may answer it in the same call.
		Betas:     []anthropic.AnthropicBeta{anthropic.AnthropicBetaServerSideFallback2026_07_01},
		Fallbacks: anthropic.BetaFallbacksParamOfDefault(),
	})
	defer stream.Close()
	var said strings.Builder
	why := anthropic.BetaStopReason("")
	for stream.Next() {
		switch e := stream.Current().AsAny().(type) {
		case anthropic.BetaRawMessageStartEvent:
			model = e.Message.Model
		case anthropic.BetaRawContentBlockDeltaEvent:
			if d, ok := e.Delta.AsAny().(anthropic.BetaTextDelta); ok {
				said.WriteString(d.Text)
				emit("token", d.Text)
			}
		case anthropic.BetaRawMessageDeltaEvent:
			why = e.Delta.StopReason
		}
	}
	if err := stream.Err(); err != nil {
		return result{}, claudeError(err)
	}
	return finish(h, "claude", model, question, said.String(), files, why == anthropic.BetaStopReasonRefusal, why == anthropic.BetaStopReasonMaxTokens)
}
```

[ui/internal/connect/models.go, lines 60 to 104](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go#L60-L104)

## See also

- [ui/internal/connect/models.go](../source/ui-connect-models.md)
