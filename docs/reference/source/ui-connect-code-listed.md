# listed in ui/internal/connect/code.go

[Documentation](../README.md) · Source reference

## Signature

```
func listed(title string, all []entry) string
```

## Source

```
func listed(title string, all []entry) string {
	var b strings.Builder
	fmt.Fprintf(&b, "### %s\n\n", title)
	if len(all) == 0 {
		b.WriteString("None.\n")
	}
	for _, e := range all {
		fmt.Fprintf(&b, "- %s %s, by %s, changed %s\n", linked(e.place, e.link), label(e.title), label(e.author), day(e.changed))
	}
	return b.String()
}
```

## Called from

- [ui/internal/connect/code.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go)

[ui/internal/connect/code.go, lines 81 to 91](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go#L81-L91)

## See also

- [ui/internal/connect/code.go](../source/ui-connect-code.md)
