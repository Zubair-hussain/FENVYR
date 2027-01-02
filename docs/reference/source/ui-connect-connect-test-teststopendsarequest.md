# TestStopEndsARequest in ui/internal/connect/connect_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func TestStopEndsARequest(t *testing.T)
```

## Source

```
func TestStopEndsARequest(t *testing.T) {
	began := make(chan bool)
	h, f, _ := services(t, map[string]http.HandlerFunc{"POST /openai/responses": func(_ http.ResponseWriter, r *http.Request) {
		_, _ = io.ReadAll(r.Body)
		close(began)
		<-r.Context().Done()
	}})
	t.Setenv("OPENAI_API_KEY", "k")
	go func() { <-began; h.Cancel() }()
	if _, _, err := run(h, "openai", "hello"); err == nil || err.Error() != "stopped" {
		t.Error(err)
	}
	if h.Cancel(); f.cancelled != 1 {
		t.Error("the engine was not stopped when nothing ran here")
	}
}
```

[ui/internal/connect/connect_test.go, lines 289 to 304](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go#L289-L304)

## See also

- [ui/internal/connect/connect_test.go](../source/ui-connect-connect-test.md)
