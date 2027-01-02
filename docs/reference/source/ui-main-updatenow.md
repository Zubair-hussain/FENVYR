# updateNow in ui/main.go

[Documentation](../README.md) · Source reference

updateNow is &quot;fenvyr update&quot;.

## Signature

```
func updateNow() error
```

## Source

```
func updateNow() error {
	var u update.Updater
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt)
	defer stop()
	s, err := u.Check(ctx)
	switch {
	case err != nil:
		return fmt.Errorf("cannot look for a new version: %w", err)
	case s.Latest == "":
		fmt.Println("Looking for new versions is switched off, because FENVYR_NO_UPDATE is set.")
		return nil
	case !s.Can:
		fmt.Printf("You have Fenvyr %s, and the newest release is %s.\n", s.Current, s.Latest)
		return update.ErrSource
	case !s.Newer:
		fmt.Printf("Fenvyr %s is the newest version.\n", s.Current)
		return nil
	}
	fmt.Printf("Updating Fenvyr %s to %s\n", s.Current, s.Latest)
	if _, err := u.Install(ctx); err != nil {
		return err
	}
	fmt.Printf("Done. What changed: %s\n", s.Notes)
	return nil
}
```

## Called from

- [ui/main.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go)

[ui/main.go, lines 148 to 172](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go#L148-L172)

## See also

- [ui/main.go](../source/ui-main.md)
