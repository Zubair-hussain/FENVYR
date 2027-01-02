# useCanva in ui/internal/connect/canva.go

[Documentation](../README.md) · Source reference

## Signature

```
func useCanva(ctx context.Context, _ *Hub, text string, emit func(string, any)) (result, error)
```

## Source

```
func useCanva(ctx context.Context, _ *Hub, text string, emit func(string, any)) (result, error) {
	head, err := canvaHead(ctx)
	if err != nil {
		return result{}, err
	}
	what, rest, _ := strings.Cut(text, " ")
	if what == "save" || what == "film" {
		id := canvaID.FindStringSubmatch(strings.TrimSpace(rest))
		if id == nil {
			return result{}, errors.New("name the design by its ID. To see the IDs, use /canva with a few words from its title")
		}
		return saveCanva(ctx, head, id[1], what == "film", emit)
	}
	emit("progress", "looking through your designs")
	q := url.Values{"limit": {"12"}, "sort_by": {"modified_descending"}}
	if text != "" {
		q = url.Values{"limit": {"12"}, "query": {strings.ToValidUTF8(text[:min(len(text), 250)], "")}}
	}
	var found struct {
		Items []struct {
			ID, Title string
			Updated   int64 `json:"updated_at"`
			Pages     int   `json:"page_count"`
		}
	}
	if err := getJSON(ctx, "Canva", canvaAPI+"/designs?"+q.Encode(), head, &found); err != nil {
		return result{}, err
	}
	if len(found.Items) == 0 {
		return result{Answer: "There is no design like that in your Canva account."}, nil
	}
	var b strings.Builder
	for _, d := range found.Items {
		if d.Title == "" {
			d.Title = "Without a title"
		}
		fmt.Fprintf(&b, "- **%s**, changed %s, `%s`\n", strings.ReplaceAll(d.Title, "*", ""), time.Unix(d.Updated, 0).Format("2 January 2006"), d.ID)
	}
	fmt.Fprintf(&b, "\nTo save one as a picture, write `/canva save %s`. For a video, write `/canva film %s`.", found.Items[0].ID, found.Items[0].ID)
	return result{Answer: b.String()}, nil
}
```

[ui/internal/connect/canva.go, lines 150 to 190](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/canva.go#L150-L190)

## See also

- [ui/internal/connect/canva.go](../source/ui-connect-canva.md)
