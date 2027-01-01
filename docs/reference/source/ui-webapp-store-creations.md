# creations in ui/internal/webapp/store.go

[Documentation](../README.md) · Source reference

## Signature

```
func creations() []made
```

## Source

```
func creations() []made {
	out := []made{}
	files, _ := os.ReadDir(gallery())
	for _, f := range files {
		if st, err := f.Info(); err == nil && st.Mode().IsRegular() && kinds[strings.ToLower(filepath.Ext(f.Name()))] != "" && !strings.Contains(f.Name(), ".part.") {
			out = append(out, made{f.Name(), st.ModTime()})
		}
	}
	slices.SortFunc(out, func(a, b made) int { return b.At.Compare(a.At) })
	return out[:min(len(out), 60)]
}
```

## Called from

- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)

[ui/internal/webapp/store.go, lines 103 to 113](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/store.go#L103-L113)

## See also

- [ui/internal/webapp/store.go](../source/ui-webapp-store.md)
