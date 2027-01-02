# readFigma in ui/internal/connect/figma.go

[Documentation](../README.md) · Source reference

## Signature

```
func readFigma(ctx context.Context, _ *Hub, text string, emit func(string, any)) (result, error)
```

## Source

```
func readFigma(ctx context.Context, _ *Hub, text string, emit func(string, any)) (result, error) {
	file, id, err := figmaPlace(text)
	if err != nil {
		return result{}, err
	}
	head := map[string]string{"X-Figma-Token": keys(figma)["key"]}
	emit("progress", "reading the design")
	if id == "" {
		var f struct {
			Name     string
			Document figmaNode
		}
		if err := getJSON(ctx, "Figma", figmaAPI+"/files/"+file+"?depth=2", head, &f); err != nil {
			return result{}, err
		}
		var b strings.Builder
		fmt.Fprintf(&b, "### %s\n\n%d pages.\n", f.Name, len(f.Document.Children))
		for _, p := range f.Document.Children {
			fmt.Fprintf(&b, "\n**%s**\n\n", p.Name)
			for i, c := range p.Children {
				if i == 40 {
					fmt.Fprintf(&b, "- and %d more\n", len(p.Children)-i)
					break
				}
				fmt.Fprintf(&b, "- %s%s\n", c.Name, c.size())
			}
		}
		b.WriteString("\nSelect a frame in Figma, copy its link, and give me that to see its layers, colours and texts.")
		return result{Answer: b.String()}, nil
	}
	var f struct {
		Name  string
		Nodes map[string]*struct{ Document figmaNode }
	}
	if err := getJSON(ctx, "Figma", figmaAPI+"/files/"+file+"/nodes?ids="+url.QueryEscape(id), head, &f); err != nil {
		return result{}, err
	}
	n := f.Nodes[id]
	if n == nil {
		return result{}, errors.New("this frame is not in the file any more")
	}
	r := result{Answer: n.Document.describe(f.Name)}
	emit("progress", "saving a picture of it")
	var pictures struct{ Images map[string]string }
	err = getJSON(ctx, "Figma", figmaAPI+"/images/"+file+"?format=png&scale=2&ids="+url.QueryEscape(id), head, &pictures)
	if err == nil && pictures.Images[id] != "" {
		r.Name, r.File, err = keep(ctx, "Figma", pictures.Images[id], "figma")
	}
	if err != nil {
		r.Answer += "\n\nThe picture could not be saved: " + err.Error()
	} else if r.File != "" {
		r.Answer += "\n\nSaved as `" + r.File + "`"
	}
	return r, nil
}
```

[ui/internal/connect/figma.go, lines 71 to 125](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/figma.go#L71-L125)

## See also

- [ui/internal/connect/figma.go](../source/ui-connect-figma.md)
