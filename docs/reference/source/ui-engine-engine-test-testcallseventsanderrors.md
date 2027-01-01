# TestCallsEventsAndErrors in ui/internal/engine/engine_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func TestCallsEventsAndErrors(t *testing.T)
```

## Source

```
func TestCallsEventsAndErrors(t *testing.T) {
	c := fake(t)
	var events []string
	r, err := c.Call("echo", map[string]any{"text": "hi"}, func(e Event) { events = append(events, e.Text()) })
	if err != nil || string(r) != `"hi"` || len(events) != 1 || events[0] != "working" {
		t.Fatalf("got %s %v %v", r, err, events)
	}
	if _, err := c.Call("fail", nil, nil); err == nil || err.Error() != "no such file" {
		t.Fatalf("got %v", err)
	}
}
```

[ui/internal/engine/engine_test.go, lines 50 to 60](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine_test.go#L50-L60)

## See also

- [ui/internal/engine/engine_test.go](../source/ui-engine-engine-test.md)
