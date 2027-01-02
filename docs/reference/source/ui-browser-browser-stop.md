# stop in ui/internal/browser/browser.go

[Documentation](../README.md) · Source reference

## Signature

```
func (b *Browser) stop()
```

## Source

```
func (b *Browser) stop() {
	if b.s != nil {
		// Asking first lets the browser end its helper processes and save.
		_ = b.s.conn.SetDeadline(time.Now().Add(2 * time.Second))
		_ = b.s.write(1, []byte(`{"id":0,"method":"Browser.close"}`))
	}
	if cmd := b.cmd; cmd != nil {
		done := make(chan struct{})
		go func() { _ = cmd.Wait(); close(done) }()
		select {
		case <-done:
		case <-time.After(3 * time.Second):
			_ = cmd.Process.Kill()
			<-done
		}
	}
	if b.s != nil {
		_ = b.s.conn.Close()
	}
	b.s, b.cmd, b.width, b.height = nil, nil, 0, 0
	b.port, b.active, b.order = "", "", nil
}
```

[ui/internal/browser/browser.go, lines 373 to 394](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go#L373-L394)

## See also

- [ui/internal/browser/browser.go](../source/ui-browser-browser.md)
