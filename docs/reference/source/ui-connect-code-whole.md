# whole in ui/internal/connect/code.go

[Documentation](../README.md) · Source reference

## Signature

```
func (e entry) whole(files []string, moreFiles bool, said []comment, total int) string
```

## Source

```
func (e entry) whole(files []string, moreFiles bool, said []comment, total int) string {
	var b strings.Builder
	fmt.Fprintf(&b, "### %s\n\n%s, %s, by %s on %s", label(e.title), linked(e.place, e.link), e.state, label(e.author), day(e.made))
	if len(e.labels) > 0 {
		fmt.Fprintf(&b, ", labels: %s", label(strings.Join(e.labels, ", ")))
	}
	b.WriteString("\n\n")
	if t := cut(e.body, 12000); t != "" {
		b.WriteString(t + "\n\n")
	}
	if len(files) > 0 {
		b.WriteString("**Changed files**\n\n")
		for _, f := range files {
			b.WriteString("- " + f + "\n")
		}
		if moreFiles {
			b.WriteString("- and more\n")
		}
		b.WriteString("\n")
	}
	if len(said) > 0 {
		b.WriteString("**Comments**")
		if total > len(said) {
			fmt.Fprintf(&b, ", the last %d of %d", len(said), total)
		}
		b.WriteString("\n\n")
		for _, c := range said {
			fmt.Fprintf(&b, "**%s**, %s\n\n%s\n\n", label(c.author), day(c.made), cut(c.text, 3000))
		}
	}
	return strings.TrimSpace(b.String())
}
```

## Called from

- [ui/internal/connect/code.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go)
- [ui/internal/update/update_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go)

[ui/internal/connect/code.go, lines 93 to 124](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go#L93-L124)

## See also

- [ui/internal/connect/code.go](../source/ui-connect-code.md)
