# start in ui/internal/browser/browser.go

[Documentation](../README.md) · Source reference

## Signature

```
func (b *Browser) start() error
```

## Source

```
func (b *Browser) start() error {
	if b.cmd != nil {
		if b.sync() == nil {
			return nil
		}
		b.stop()
	}
	path := Find()
	if path == "" {
		return errors.New("install Microsoft Edge, Google Chrome or Chromium to use the browser")
	}
	if err := os.MkdirAll(b.Profile, 0o700); err != nil {
		return err
	}
	note := filepath.Join(b.Profile, "DevToolsActivePort")
	_ = os.Remove(note)
	// The port is picked by the browser and listens on this computer only. Web
	// pages cannot use it: the browser refuses connections that name an origin.
	cmd := exec.Command(path, "--headless=new", "--remote-debugging-port=0", "--user-data-dir="+b.Profile,
		"--no-first-run", "--no-default-browser-check", "--disable-sync", "--disable-extensions", "--mute-audio", "about:blank")
	if err := cmd.Start(); err != nil {
		return err
	}
	b.cmd = cmd
	for end := time.Now().Add(20 * time.Second); time.Now().Before(end); time.Sleep(100 * time.Millisecond) {
		raw, err := os.ReadFile(note)
		if err != nil {
			continue
		}
		port, _, _ := strings.Cut(string(raw), "\n")
		b.port = strings.TrimSpace(port)
		if b.sync() == nil && b.s != nil {
			return nil
		}
	}
	b.stop()
	return errors.New("the browser did not start")
}
```

## Called from

- [engine/src/audit.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs)
- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)
- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
- [engine/src/main.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/main.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [engine/src/watchdog/limits.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/limits.rs)
- [ui/internal/browser/browser.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)
- [ui/main.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go)

[ui/internal/browser/browser.go, lines 121 to 158](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go#L121-L158)

## See also

- [ui/internal/browser/browser.go](../source/ui-browser-browser.md)
