# projects in ui/internal/webapp/store.go

[Documentation](../README.md) · Source reference

## Signature

```
func projects() []string
```

## Source

```
func projects() []string {
	var all []string
	if b, err := os.ReadFile(filepath.Join(dataDir(), "projects.json")); err == nil {
		_ = json.Unmarshal(b, &all)
	}
	return slices.DeleteFunc(all, func(p string) bool { st, err := os.Stat(p); return err != nil || !st.IsDir() })
}
```

## Called from

- [ui/internal/webapp/store.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/store.go)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)

[ui/internal/webapp/store.go, lines 59 to 65](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/store.go#L59-L65)

## See also

- [ui/internal/webapp/store.go](../source/ui-webapp-store.md)
