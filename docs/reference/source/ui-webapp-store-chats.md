# chats in ui/internal/webapp/store.go

[Documentation](../README.md) · Source reference

## Signature

```
func chats() []chatInfo
```

## Source

```
func chats() []chatInfo {
	out := []chatInfo{}
	files, _ := filepath.Glob(filepath.Join(dataDir(), "chats", "*.json"))
	for _, f := range files {
		var c chatInfo
		if b, err := os.ReadFile(f); err == nil && json.Unmarshal(b, &c) == nil && c.ID+".json" == filepath.Base(f) {
			out = append(out, c)
		}
	}
	slices.SortFunc(out, func(a, b chatInfo) int { return b.Updated.Compare(a.Updated) })
	return out[:min(len(out), 200)]
}
```

## Called from

- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)

[ui/internal/webapp/store.go, lines 46 to 57](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/store.go#L46-L57)

## See also

- [ui/internal/webapp/store.go](../source/ui-webapp-store.md)
