# gallery in ui/internal/webapp/store.go

[Documentation](../README.md) · Source reference

gallery is where the engine keeps what it makes. See engine/src/create.rs.

## Signature

```
func gallery() string
```

## Source

```
func gallery() string {
	if d := os.Getenv("FENVYR_GALLERY"); d != "" {
		return d
	}
	home, _ := os.UserHomeDir()
	return filepath.Join(home, "Fenvyr")
}
```

## Called from

- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/serve.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/serve.rs)
- [ui/internal/webapp/store.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/store.go)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)

[ui/internal/webapp/store.go, lines 38 to 44](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/store.go#L38-L44)

## See also

- [ui/internal/webapp/store.go](../source/ui-webapp-store.md)
