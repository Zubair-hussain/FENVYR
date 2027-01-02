# install in ui/internal/update/update.go

[Documentation](../README.md) · Source reference

## Signature

```
func install(ctx context.Context, from, app string) error
```

## Source

```
func install(ctx context.Context, from, app string) error {
	name := archive()
	sums, err := download(ctx, from+"SHA256SUMS", 1<<20)
	if err != nil {
		return err
	}
	pack, err := download(ctx, from+name, 1<<30)
	if err != nil {
		return err
	}
	if got := sha256.Sum256(pack); hex.EncodeToString(got[:]) != wanted(string(sums), name) {
		return errors.New("the download is damaged: its hash does not match. Nothing was changed")
	}
	// Next to the app, so that moving files is one step on the same disk.
	tmp, err := os.MkdirTemp(filepath.Dir(app), "app.new-")
	if err != nil {
		return err
	}
	defer os.RemoveAll(tmp)
	if strings.HasSuffix(name, ".zip") {
		err = unzip(pack, tmp)
	} else {
		err = untar(pack, tmp)
	}
	if err != nil {
		return fmt.Errorf("the download cannot be opened: %w. Nothing was changed", err)
	}
	exe := ""
	if runtime.GOOS == "windows" {
		exe = ".exe"
	}
	for _, f := range []string{"fenvyr" + exe, "fenvyr-engine" + exe} {
		if st, err := os.Stat(filepath.Join(tmp, f)); err != nil || !st.Mode().IsRegular() {
			return errors.New("the download is not complete. Nothing was changed")
		}
	}
	return swap(app, tmp)
}
```

## Called from

- [ui/internal/update/update.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go)
- [ui/internal/update/update_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go)

[ui/internal/update/update.go, lines 197 to 234](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go#L197-L234)

## See also

- [ui/internal/update/update.go](../source/ui-update-update.md)
