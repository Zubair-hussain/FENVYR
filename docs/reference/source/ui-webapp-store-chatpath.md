# chatPath in ui/internal/webapp/store.go

[Documentation](../README.md) · Source reference

## Signature

```
func chatPath(id string) (string, error)
```

## Source

```
func chatPath(id string) (string, error) {
	if !chatID.MatchString(id) {
		return "", errors.New("unknown chat")
	}
	return filepath.Join(dataDir(), "chats", id+".json"), nil
}
```

## Called from

- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)

[ui/internal/webapp/store.go, lines 37 to 42](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/store.go#L37-L42)

## See also

- [ui/internal/webapp/store.go](../source/ui-webapp-store.md)
