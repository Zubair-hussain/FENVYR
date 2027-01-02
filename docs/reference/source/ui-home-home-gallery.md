# Gallery in ui/internal/home/home.go

[Documentation](../README.md) · Source reference

Gallery is where pictures and videos are kept. See engine/src/create.rs.

## Signature

```
func Gallery() string
```

## Source

```
func Gallery() string {
	if d := os.Getenv("FENVYR_GALLERY"); d != "" {
		return d
	}
	home, _ := os.UserHomeDir()
	return filepath.Join(home, "Fenvyr")
}
```

## Called from

- [ui/internal/connect/connect.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go)

[ui/internal/home/home.go, lines 20 to 26](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/home/home.go#L20-L26)

## See also

- [ui/internal/home/home.go](../source/ui-home-home.md)
