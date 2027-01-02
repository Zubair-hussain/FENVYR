# TestNotion in ui/internal/connect/places_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func TestNotion(t *testing.T)
```

## Source

```
func TestNotion(t *testing.T) {
	const id = "b55c9c91384d452b81dbd1ef79372b75"
	var body string
	h, _, _ := services(t, map[string]http.HandlerFunc{
		"POST /notion/search": with(t, nil, sent(&body, say(`{"results":[{"object":"page","id":"x"},{"url":"https://app.notion.com/p/Plan-`+id+`","last_edited_time":"2026-12-05T10:00:00Z","properties":{"Name":{"type":"title","title":[{"plain_text":"Big "},{"plain_text":"plan"}]}}}]}`))),
		"GET /notion/pages/" + id + "/markdown": func(w http.ResponseWriter, r *http.Request) {
			if r.Header.Get("Notion-Version") != "2026-12-01" {
				t.Error("no version")
			}
			say(`{"markdown":"# Plan\nBake.","truncated":true}`)(w, r)
		},
	})
	t.Setenv("NOTION_TOKEN", "k")
	r, _, err := run(h, "notion", "plan")
	if err != nil || !strings.Contains(body, `"query":"plan"`) || strings.Count(r.Answer, "\n- ") != 1 {
		t.Error(err, body, r.Answer)
	}
	holds(t, r.Answer, "[Big plan](https://app.notion.com/p/Plan-"+id+"), changed 2026-12-05")
	if _, _, err = run(h, "notion", ""); err != nil || !strings.Contains(body, "last_edited_time") || strings.Contains(body, "query") {
		t.Error(err, body)
	}
	for _, q := range []string{id, "https://app.notion.com/p/Plan-" + id + "?pvs=4", "https://www.notion.so/team/" + strings.Repeat("0", 32) + "?v=1&p=" + id} {
		r, _, err = run(h, "notion", q)
		if err != nil {
			t.Fatal(q, err)
		}
		holds(t, r.Answer, "Bake.", "only the first part")
	}
}
```

[ui/internal/connect/places_test.go, lines 145 to 173](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/places_test.go#L145-L173)

## See also

- [ui/internal/connect/places_test.go](../source/ui-connect-places-test.md)
