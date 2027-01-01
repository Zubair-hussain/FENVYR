# dataDir in ui/internal/webapp/store.go

[Documentation](../README.md) · Source reference

## Signature

```
func dataDir() string
```

## Source

```
func dataDir() string {
	if d := os.Getenv("FENVYR_HOME"); d != "" {
		return d
	}
	home, _ := os.UserHomeDir()
	return filepath.Join(home, ".fenvyr")
}
```

## Called from

- [ui/internal/webapp/store.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/store.go)

[ui/internal/webapp/store.go, lines 29 to 35](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/store.go#L29-L35)

## See also

- [ui/internal/webapp/store.go](../source/ui-webapp-store.md)
