# Check in ui/internal/update/update.go

[Documentation](../README.md) · Source reference

Check finds out whether there is a newer version.

## Signature

```
func (u *Updater) Check(ctx context.Context) (State, error)
```

## Source

```
func (u *Updater) Check(ctx context.Context) (State, error) {
	u.mu.Lock()
	defer u.mu.Unlock()
	if u.current == "" {
		u.current = version()
	}
	s := State{Current: u.current, Can: installed()}
	if os.Getenv("FENVYR_NO_UPDATE") != "" || u.current == "" {
		return s, nil
	}
	if u.latest == "" || time.Since(u.asked) > again {
		v, err := newest(ctx)
		if err != nil {
			return s, err
		}
		u.latest, u.asked = v, time.Now()
	}
	s.Latest, s.Newer, s.Notes = u.latest, s.Can && Newer(u.latest, u.current), Releases+"/tag/v"+u.latest
	return s, nil
}
```

## Called from

- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)
- [ui/internal/update/update.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go)
- [ui/internal/update/update_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)
- [ui/main.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go)

[ui/internal/update/update.go, lines 98 to 117](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go#L98-L117)

## See also

- [ui/internal/update/update.go](../source/ui-update-update.md)
