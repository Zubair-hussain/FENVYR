# swap in ui/internal/update/update.go

[Documentation](../README.md) · Source reference

swap moves the old files aside and the new ones in, one by one: Windows does not move a folder while a program in it runs, but it does move the program. When one step fails, everything goes back to where it was.

## Signature

```
func swap(app, fresh string) error
```

## Source

```
func swap(app, fresh string) error {
	old, err := os.MkdirTemp(filepath.Dir(app), "app.old-")
	if err != nil {
		return err
	}
	var undo []func()
	move := func(from, to string) error {
		err := os.Rename(from, to)
		if err == nil {
			undo = append(undo, func() { _ = os.Rename(to, from) })
		}
		return err
	}
	all := func(from, to string) error {
		list, err := os.ReadDir(from)
		if err != nil {
			return err
		}
		for _, e := range list {
			if err := move(filepath.Join(from, e.Name()), filepath.Join(to, e.Name())); err != nil {
				return err
			}
		}
		return nil
	}
	if err = all(app, old); err == nil {
		err = all(fresh, app)
	}
	if err != nil {
		for i := len(undo) - 1; i >= 0; i-- {
			undo[i]()
		}
		_ = os.Remove(old)
		return fmt.Errorf("the files are in use. Close other Fenvyr windows and try again (%w)", err)
	}
	_ = os.RemoveAll(old) // what still runs stays until Clean
	return nil
}
```

[ui/internal/update/update.go, lines 338 to 375](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go#L338-L375)

## See also

- [ui/internal/update/update.go](../source/ui-update-update.md)
