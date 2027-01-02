# useNotion in ui/internal/connect/notion.go

[Documentation](../README.md) · Source reference

## Signature

```
func useNotion(ctx context.Context, _ *Hub, text string, emit func(string, any)) (result, error)
```

## Source

```
func useNotion(ctx context.Context, _ *Hub, text string, emit func(string, any)) (result, error) {
	head := notionHead(keys(notion)["key"])
	id, ok := notionPage(text)
	if strings.Contains(text, " ") {
		ok = false
	}
	if !ok && strings.HasPrefix(text, "https://") {
		return result{}, errors.New("paste the link of a page in Notion")
	}
	if ok {
		emit("progress", "reading the page")
		var page struct {
			Markdown  string
			Truncated bool
		}
		if err := getJSON(ctx, "Notion", notionAPI+"/pages/"+id+"/markdown?markdown_version=v2", head, &page); err != nil {
			return result{}, err
		}
		out := strings.TrimSpace(page.Markdown)
		if out == "" {
			out = "This page is empty."
		}
		if page.Truncated {
			out += "\n\n(Notion sent only the first part of this page.)"
		}
		return result{Answer: out}, nil
	}
	emit("progress", "asking Notion")
	ask := map[string]any{"page_size": 30, "filter": map[string]string{"property": "object", "value": "page"}}
	title := "Pages that changed last"
	if text != "" {
		ask["query"], title = text, "Pages in Notion"
	} else {
		ask["sort"] = map[string]string{"timestamp": "last_edited_time", "direction": "descending"}
	}
	body, err := json.Marshal(ask)
	if err != nil {
		return result{}, err
	}
	res, err := fetch(ctx, "Notion", "POST", notionAPI+"/search", head, body)
	if err != nil {
		return result{}, err
	}
	var got struct {
		Results []struct {
			URL        string
			Changed    string `json:"last_edited_time"`
			Properties map[string]struct {
				Type  string
				Title []struct {
					Text string `json:"plain_text"`
				}
			}
		}
	}
	if err := decode("Notion", res, &got); err != nil {
		return result{}, err
	}
	var b strings.Builder
	fmt.Fprintf(&b, "### %s\n\n", title)
// … 26 more lines
```

[ui/internal/connect/notion.go, lines 48 to 133](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/notion.go#L48-L133)

## See also

- [ui/internal/connect/notion.go](../source/ui-connect-notion.md)
