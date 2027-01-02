# describe in ui/internal/connect/figma.go

[Documentation](../README.md) · Source reference

describe writes down what a developer needs to build a frame.

## Signature

```
func (n figmaNode) describe(file string) string
```

## Source

````
func (n figmaNode) describe(file string) string {
	var layers, texts strings.Builder
	colours, fonts := map[string]int{}, map[string]int{}
	shown, more, words := 0, 0, 0
	var walk func(figmaNode, int)
	walk = func(n figmaNode, deep int) {
		if n.Visible != nil && !*n.Visible {
			return
		}
		for _, f := range n.Fills {
			if f.Type == "SOLID" && f.Color != nil && (f.Visible == nil || *f.Visible) {
				colours[fmt.Sprintf("#%02x%02x%02x", int(f.Color.R*255+.5), int(f.Color.G*255+.5), int(f.Color.B*255+.5))]++
			}
		}
		if s := n.Style; s != nil && s.FontFamily != "" {
			fonts[fmt.Sprintf("%s %.0f, %.0f px", s.FontFamily, s.FontWeight, s.FontSize)]++
		}
		if t := strings.Join(strings.Fields(n.Characters), " "); t != "" && words < 60 {
			fmt.Fprintf(&texts, "- %s\n", t)
			words++
		}
		if shown < 80 {
			shown++
			line := strings.ToLower(strings.ReplaceAll(n.Type, "_", " ")) + " \"" + n.Name + "\"" + n.size()
			if n.LayoutMode != "" && n.LayoutMode != "NONE" {
				line += fmt.Sprintf(", %s with gap %.0f", strings.ToLower(n.LayoutMode), n.ItemSpacing)
			}
			if n.CornerRadius > 0 {
				line += fmt.Sprintf(", corners %.0f", n.CornerRadius)
			}
			layers.WriteString(strings.Repeat("  ", deep) + strings.ReplaceAll(line, "`", "'") + "\n")
		} else {
			more++
		}
		for _, c := range n.Children {
			walk(c, deep+1)
		}
	}
	walk(n, 0)
	if more > 0 {
		fmt.Fprintf(&layers, "and %d more\n", more)
	}
	out := fmt.Sprintf("### %s\n\nFrom %s%s\n\n**Layers**\n\n```text\n%s```\n", n.Name, file, n.size(), layers.String())
	if len(colours) > 0 {
		out += "\n**Colours**\n\n" + often(colours, 12)
	}
	if len(fonts) > 0 {
		out += "\n**Fonts**\n\n" + often(fonts, 12)
	}
	if words > 0 {
		out += "\n**Texts**\n\n" + texts.String()
	}
	return strings.TrimRight(out, "\n")
}
````

## Called from

- [ui/internal/connect/figma.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/figma.go)

[ui/internal/connect/figma.go, lines 135 to 188](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/figma.go#L135-L188)

## See also

- [ui/internal/connect/figma.go](../source/ui-connect-figma.md)
