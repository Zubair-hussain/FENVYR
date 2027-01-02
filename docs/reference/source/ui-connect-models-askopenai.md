# askOpenAI in ui/internal/connect/models.go

[Documentation](../README.md) · Source reference

## Signature

```
func askOpenAI(ctx context.Context, h *Hub, text string, emit func(string, any)) (result, error)
```

## Source

```
func askOpenAI(ctx context.Context, h *Hub, text string, emit func(string, any)) (result, error) {
	question, files, err := h.attach(text)
	if err != nil || text == "" {
		return result{}, orEmpty(err)
	}
	model := chosen("FENVYR_OPENAI_MODEL", "gpt-6.3-astra")
	type message struct {
		Role    string `json:"role"`
		Content string `json:"content"`
	}
	var input []message
	for _, t := range append(h.talk("openai"), turn{true, question}) {
		role := "assistant"
		if t.me {
			role = "user"
		}
		input = append(input, message{role, t.text})
	}
	// store: OpenAI does not have to keep the conversation for us.
	body, err := json.Marshal(map[string]any{"model": model, "instructions": manner, "input": input, "stream": true, "store": false})
	if err != nil {
		return result{}, err
	}
	emit("progress", "asking "+model)
	head := bearer(keys(openai)["key"])
	head["Content-Type"] = "application/json"
	res, err := fetch(ctx, "OpenAI", http.MethodPost, openaiAPI+"/responses", head, body)
	if err != nil {
		return result{}, err
	}
	defer res.Body.Close()
	var said strings.Builder
	var declined, cut, done bool
	lines := bufio.NewReader(res.Body)
	for !done {
		line, err := lines.ReadString('\n')
		if data, ok := strings.CutPrefix(strings.TrimSpace(line), "data:"); ok {
			var e struct {
				Type, Delta, Message string
				Response             struct {
					Model string
					Error *struct{ Message string }
				}
			}
			_ = json.Unmarshal([]byte(data), &e)
			switch e.Type {
			case "response.output_text.delta":
				said.WriteString(e.Delta)
				emit("token", e.Delta)
			case "response.refusal.delta":
				declined = true
			case "response.completed":
				done = true
			case "response.incomplete":
				done, cut = true, true
			case "response.failed", "error":
				why := e.Message
				if e.Response.Error != nil {
					why = e.Response.Error.Message
				}
// … 12 more lines
```

[ui/internal/connect/models.go, lines 143 to 214](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go#L143-L214)

## See also

- [ui/internal/connect/models.go](../source/ui-connect-models.md)
