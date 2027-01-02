# claudeEvents in ui/internal/connect/connect_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func claudeEvents(text, why string) http.HandlerFunc
```

## Source

```
func claudeEvents(text, why string) http.HandlerFunc {
	return events(
		`{"type":"message_start","message":{"id":"m","type":"message","role":"assistant","model":"claude-test","content":[],"stop_reason":null,"stop_sequence":null,"usage":{"input_tokens":1,"output_tokens":1}}}`,
		`{"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}`,
		`{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"`+text+`"}}`,
		`{"type":"content_block_stop","index":0}`,
		`{"type":"message_delta","delta":{"stop_reason":"`+why+`","stop_sequence":null},"usage":{"output_tokens":5}}`,
		`{"type":"message_stop"}`)
}
```

## Called from

- [ui/internal/connect/connect_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go)

[ui/internal/connect/connect_test.go, lines 241 to 249](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go#L241-L249)

## See also

- [ui/internal/connect/connect_test.go](../source/ui-connect-connect-test.md)
