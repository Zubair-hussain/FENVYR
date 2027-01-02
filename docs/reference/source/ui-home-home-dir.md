# Dir in ui/internal/home/home.go

[Documentation](../README.md) · Source reference

Dir holds settings, chats and models. FENVYR_HOME overrides ~/.fenvyr.

## Signature

```
func Dir() string
```

## Source

```
func Dir() string {
	if d := os.Getenv("FENVYR_HOME"); d != "" {
		return d
	}
	home, _ := os.UserHomeDir()
	return filepath.Join(home, ".fenvyr")
}
```

[ui/internal/home/home.go, lines 11 to 17](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/home/home.go#L11-L17)

## See also

- [ui/internal/home/home.go](../source/ui-home-home.md)
