# attach in ui/internal/connect/connect.go

[Documentation](../README.md) · Source reference

attach adds the files that are named with an @ to the question.

## Signature

```
func (h *Hub) attach(question string) (string, []string, error)
```

## Source

```
func (h *Hub) attach(question string) (string, []string, error) {
	var files []string
	var more strings.Builder
	for _, m := range named.FindAllStringSubmatch(question, -1) {
		name := strings.ReplaceAll(strings.TrimRight(m[1], ".,:;!?)"), `\`, "/")
		if slices.Contains(files, name) {
			continue
		}
		if secret.MatchString(name) {
			return "", nil, fmt.Errorf("%s usually holds passwords or keys, so it is not sent", name)
		}
		b, err := h.read(name)
		if err != nil {
			return "", nil, fmt.Errorf("cannot send %s: %w", name, err)
		}
		files = append(files, name)
		fmt.Fprintf(&more, "\n\n<file path=%q>\n%s\n</file>", name, b)
	}
	return question + more.String(), files, nil
}
```

## Called from

- [ui/internal/connect/models.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go)

[ui/internal/connect/connect.go, lines 305 to 324](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go#L305-L324)

## See also

- [ui/internal/connect/connect.go](../source/ui-connect-connect.md)
