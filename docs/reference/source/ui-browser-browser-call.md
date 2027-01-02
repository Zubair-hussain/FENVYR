# call in ui/internal/browser/browser.go

[Documentation](../README.md) · Source reference

call sends one command and waits for its answer. Events are skipped.

## Signature

```
func (b *Browser) call(method string, params map[string]any, out any) error
```

## Source

```
func (b *Browser) call(method string, params map[string]any, out any) error {
	b.id++
	msg, err := json.Marshal(map[string]any{"id": b.id, "method": method, "params": params})
	if err != nil {
		return err
	}
	_ = b.s.conn.SetDeadline(time.Now().Add(20 * time.Second))
	if err := b.s.write(1, msg); err != nil {
		b.drop()
		return errors.New("the tab stopped. Try again")
	}
	for {
		raw, err := b.s.read()
		if err != nil {
			b.drop()
			return errors.New("the tab stopped. Try again")
		}
		var r struct {
			ID     int             `json:"id"`
			Result json.RawMessage `json:"result"`
			Error  *struct {
				Message string `json:"message"`
			} `json:"error"`
		}
		if json.Unmarshal(raw, &r) != nil || r.ID != b.id {
			continue
		}
		if r.Error != nil {
			return errors.New(r.Error.Message)
		}
		if out != nil {
			return json.Unmarshal(r.Result, out)
		}
		return nil
	}
}
```

[ui/internal/browser/browser.go, lines 161 to 196](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go#L161-L196)

## See also

- [ui/internal/browser/browser.go](../source/ui-browser-browser.md)
