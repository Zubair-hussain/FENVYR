# Install in ui/internal/update/update.go

[Documentation](../README.md) · Source reference

Install puts the newest version in place of this one. What runs keeps running: the old files are moved aside and removed at the next start.

## Signature

```
func (u *Updater) Install(ctx context.Context) (string, error)
```

## Source

```
func (u *Updater) Install(ctx context.Context) (string, error) {
	s, err := u.Check(ctx)
	if err != nil {
		return "", fmt.Errorf("GitHub cannot be reached: %w", err)
	}
	if !s.Can {
		return "", ErrSource
	}
	if !s.Newer {
		return "", errors.New("this is already the newest version")
	}
	u.mu.Lock()
	defer u.mu.Unlock()
	return s.Latest, install(ctx, Releases+"/download/v"+s.Latest+"/", appDir())
}
```

## Called from

- [ui/internal/tui/tui.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/tui.go)
- [ui/internal/update/update_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)
- [ui/main.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go)

[ui/internal/update/update.go, lines 181 to 195](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go#L181-L195)

## See also

- [ui/internal/update/update.go](../source/ui-update-update.md)
