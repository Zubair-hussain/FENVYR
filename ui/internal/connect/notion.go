package connect

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"net/url"
	"regexp"
	"strings"
)

var notionAPI = "https://api.notion.com/v1"

var notion = &Service{
	Name: "notion", Title: "Notion", About: "Finds your pages, and reads one", Args: "[words | link to a page]",
	How: "In Notion's developer portal, make a new connection with an API token. Under Configuration let it only read content and copy the token, and under Content access choose the pages it may see.", Link: "https://app.notion.com/developers/connections",
	Fields: []Field{{"key", "API token", true}}, env: "NOTION_TOKEN",
	connect: func(ctx context.Context, _ *Hub, with map[string]string, tell func(string)) error {
		tell("checking the token")
		var me struct{ ID string }
		return getJSON(ctx, "Notion", notionAPI+"/users/me", notionHead(with["key"]), &me)
	},
}

func notionHead(key string) map[string]string {
	h := bearer(key)
	h["Notion-Version"], h["Content-Type"] = "2026-12-01", "application/json"
	return h
}

var notionID = regexp.MustCompile(`(?i)([0-9a-f]{32}|[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12})$`)

// notionPage finds the page in a link. The ID stands at the end of the path,
// or in p when the page is open on top of another.
func notionPage(text string) (string, bool) {
	u, err := url.Parse(text)
	if err != nil {
		return "", false
	}
	if p := notionID.FindString(u.Query().Get("p")); p != "" {
		return p, true
	}
	p := notionID.FindString(strings.TrimRight(u.Path, "/"))
	return p, p != ""
}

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
	shown := 0
	for _, p := range got.Results {
		if p.URL == "" {
			continue // a page this connection may not open
		}
		shown++
		name := ""
		for _, v := range p.Properties {
			if v.Type == "title" {
				for _, t := range v.Title {
					name += t.Text
				}
			}
		}
		if strings.TrimSpace(name) == "" {
			name = "Untitled"
		}
		fmt.Fprintf(&b, "- %s, changed %s\n", linked(name, p.URL), day(p.Changed))
	}
	if shown == 0 {
		b.WriteString("None. A connection sees only the pages you gave it access to in Notion.")
	} else {
		b.WriteString("\nTo read one, use: `/notion` and its link.")
	}
	return result{Answer: b.String()}, nil
}
