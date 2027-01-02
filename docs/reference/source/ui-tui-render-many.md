# many in ui/internal/tui/render.go

[Documentation](../README.md) · Source reference

## Signature

```
func many(n int, word string) string
```

## Source

```
func many(n int, word string) string { return plural(strconv.Itoa(n), word) }
```

[ui/internal/tui/render.go, lines 194 to 194](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/tui/render.go#L194-L194)

## See also

- [ui/internal/tui/render.go](../source/ui-tui-render.md)
