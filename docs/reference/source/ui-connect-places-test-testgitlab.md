# TestGitLab in ui/internal/connect/places_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func TestGitLab(t *testing.T)
```

## Source

```
func TestGitLab(t *testing.T) {
	item := `{"title":"Cart fails","state":"opened","description":"It adds twice.","user_notes_count":2,"web_url":"https://gitlab.com/a/b/shop/-/merge_requests/3","created_at":"2026-12-01","updated_at":"2026-12-05","author":{"username":"mia"},"references":{"full":"a/b/shop!3"}}`
	h, _, _ := services(t, map[string]http.HandlerFunc{
		"GET /gitlab/issues":                       with(t, map[string]string{"scope": "assigned_to_me", "state": "opened"}, say(`[]`)),
		"GET /gitlab/merge_requests":               with(t, map[string]string{"scope": "assigned_to_me"}, say(`[`+item+`]`)),
		"GET /gitlab/projects/{id}/issues":         with(t, nil, say(`[]`)),
		"GET /gitlab/projects/{id}/merge_requests": with(t, nil, say(`[`+item+`]`)),
		"GET /gitlab/projects/{id}/merge_requests/3": func(w http.ResponseWriter, r *http.Request) {
			if r.PathValue("id") != "a/b/shop" {
				t.Error(r.PathValue("id"))
			}
			say(item)(w, r)
		},
		"GET /gitlab/projects/{id}/merge_requests/3/diffs": with(t, nil, say(`[{"new_path":"cart.go","new_file":true}]`)),
		"GET /gitlab/projects/{id}/merge_requests/3/notes": with(t, map[string]string{"activity_filter": "only_comments"}, say(`[{"body":"Second","author":{"username":"ben"}},{"body":"First","author":{"username":"mia"}}]`)),
	})
	t.Setenv("GITLAB_TOKEN", "k")
	for _, q := range []string{"", "a/b/shop", "https://gitlab.com/a/b/shop"} {
		r, _, err := run(h, "gitlab", q)
		if err != nil {
			t.Fatal(q, err)
		}
		holds(t, r.Answer, "[a/b/shop!3](https://gitlab.com/a/b/shop/-/merge_requests/3) Cart fails, by mia", "None.")
	}
	for _, q := range []string{"a/b/shop!3", "https://gitlab.com/a/b/shop/-/merge_requests/3/diffs#note_1"} {
		r, _, err := run(h, "gitlab", q)
		if err != nil {
			t.Fatal(q, err)
		}
		holds(t, r.Answer, "It adds twice.", "`cart.go`, added", "First")
		if strings.Index(r.Answer, "First") > strings.Index(r.Answer, "Second") {
			t.Error("the comments are not in the order they were written")
		}
	}
	for text, want := range map[string]string{"a/b#4": "a/b issues 4", "https://gitlab.com/a/b/-/work_items/4": "a/b issues 4", "https://gitlab.com/a/b/-/issues/4?x=1": "a/b issues 4", "https://gitlab.com/a/b/-/tree/main": "a/b issues "} {
		p, k, n, ok := gitlabPlace(text)
		if got := fmt.Sprintf("%s %s %s", p, k, n); !ok || got != want {
			t.Errorf("%s: %q", text, got)
		}
	}
	for _, text := range []string{"login", "two words", "https://gitlab.example.com/a/b"} {
		if _, _, _, ok := gitlabPlace(text); ok {
			t.Error(text, "was taken for a project")
		}
	}
}
```

[ui/internal/connect/places_test.go, lines 98 to 143](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/places_test.go#L98-L143)

## See also

- [ui/internal/connect/places_test.go](../source/ui-connect-places-test.md)
