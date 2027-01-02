# often in ui/internal/connect/figma.go

[Documentation](../README.md) · Source reference

often lists the most used first.

## Signature

```
func often(count map[string]int, most int) string
```

## Source

```
func often(count map[string]int, most int) string {
	var all []string
	for k := range count {
		all = append(all, k)
	}
	slices.SortFunc(all, func(a, b string) int {
		if d := count[b] - count[a]; d != 0 {
			return d
		}
		return strings.Compare(a, b)
	})
	var b strings.Builder
	for _, k := range all[:min(most, len(all))] {
		fmt.Fprintf(&b, "- `%s`, used %d times\n", k, count[k])
	}
	return strings.ReplaceAll(b.String(), "used 1 times", "used once")
}
```

## Called from

- [ui/internal/connect/figma.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/figma.go)

[ui/internal/connect/figma.go, lines 191 to 207](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/figma.go#L191-L207)

## See also

- [ui/internal/connect/figma.go](../source/ui-connect-figma.md)
