# TestSlack in ui/internal/connect/places_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func TestSlack(t *testing.T)
```

## Source

```
func TestSlack(t *testing.T) {
	looked := 0
	h, _, _ := services(t, map[string]http.HandlerFunc{
		"GET /slack/conversations.list": func(w http.ResponseWriter, r *http.Request) {
			if r.URL.Query().Get("cursor") == "" {
				say(`{"ok":true,"channels":[{"id":"C1","name":"random","is_member":true}],"response_metadata":{"next_cursor":"two="}}`)(w, r)
				return
			}
			with(t, map[string]string{"cursor": "two="}, say(`{"ok":true,"channels":[{"id":"C2","name":"bakers","is_member":true,"is_private":true,"topic":{"value":"Bread &amp; rolls"}},{"id":"C3","name":"other"}]}`))(w, r)
		},
		"GET /slack/conversations.history": with(t, map[string]string{"channel": "C2"}, say(`{"ok":true,"messages":[
			{"user":"U1","text":"See <https://example.com/a|the plan>, <@U2> in <#C1|random> &lt;now&gt; <!here>","ts":"1796119200.000100","reply_count":2},
			{"subtype":"channel_join","user":"U2","text":"joined","ts":"1796119100.0"},
			{"user":"U1","text":"Good morning","ts":"1796119000.0"}]}`)),
		"GET /slack/users.info": func(w http.ResponseWriter, r *http.Request) {
			looked++
			if r.URL.Query().Get("user") == "U1" {
				say(`{"ok":true,"user":{"name":"mia","real_name":"Mia B","profile":{"display_name":""}}}`)(w, r)
				return
			}
			say(`{"ok":false,"error":"user_not_found"}`)(w, r)
		},
	})
	t.Setenv("SLACK_TOKEN", "k")
	r, _, err := run(h, "slack", "")
	if err != nil || strings.Contains(r.Answer, "other") {
		t.Error(err, r.Answer)
	}
	holds(t, r.Answer, "#bakers, private: Bread & rolls\n- #random")
	for _, q := range []string{"#Bakers", "https://team.slack.com/archives/C2/p1796119200000100"} {
		looked = 0
		r, _, err = run(h, "slack", q)
		if err != nil {
			t.Fatal(q, err)
		}
		holds(t, r.Answer, "**Mia B**", "[the plan](https://example.com/a), @U2 in #random <now> @here", "Replies: 2")
		if looked != 2 || strings.Contains(r.Answer, "joined") || strings.Index(r.Answer, "Good morning") > strings.Index(r.Answer, "the plan") {
			t.Error(looked, r.Answer)
		}
	}
	if _, _, err = run(h, "slack", "#nowhere"); err == nil || !strings.Contains(err.Error(), "#nowhere") {
		t.Error(err)
	}
	if _, _, err = run(h, "slack", "what is new"); err == nil {
		t.Error("a sentence was taken for a channel")
	}
	h, _, _ = services(t, map[string]http.HandlerFunc{"GET /slack/conversations.list": say(`{"ok":false,"error":"missing_scope","needed":"groups:read"}`)})
	t.Setenv("SLACK_TOKEN", "k")
	if _, _, err = run(h, "slack", ""); err == nil || !strings.Contains(err.Error(), "groups:read") {
		t.Error(err)
	}
}
```

[ui/internal/connect/places_test.go, lines 175 to 226](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/places_test.go#L175-L226)

## See also

- [ui/internal/connect/places_test.go](../source/ui-connect-places-test.md)
