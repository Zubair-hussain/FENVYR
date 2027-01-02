# figmaPlace in ui/internal/connect/figma.go

[Documentation](../README.md) · Source reference

figmaPlace finds the file and the frame in a link.

## Signature

```
func figmaPlace(text string) (file, node string, err error)
```

## Source

```
func figmaPlace(text string) (file, node string, err error) {
	text = strings.Trim(strings.TrimSpace(text), "<>\"'")
	m := figmaLink.FindStringSubmatch(text)
	u, bad := url.Parse(text)
	if m == nil || bad != nil {
		return "", "", errors.New("paste the link of a Figma file or frame, such as https://www.figma.com/design/...")
	}
	file = m[1]
	if m[2] != "" {
		file = m[2]
	}
	node = strings.ReplaceAll(u.Query().Get("node-id"), "-", ":")
	if node != "" && !regexp.MustCompile(`^[A-Za-z0-9:;]+$`).MatchString(node) {
		return "", "", errors.New("the frame in this link cannot be read")
	}
	return file, node, nil
}
```

## Called from

- [ui/internal/connect/figma.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/figma.go)

[ui/internal/connect/figma.go, lines 53 to 69](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/figma.go#L53-L69)

## See also

- [ui/internal/connect/figma.go](../source/ui-connect-figma.md)
