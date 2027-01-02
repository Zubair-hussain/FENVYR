# TestGitHub in ui/internal/connect/places_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func TestGitHub(t *testing.T)
```

## Source

```
func TestGitHub(t *testing.T) {
	item := `{"number":12,"title":"Cart [beta] fails","state":"open","body":"It adds twice.","comments":130,"html_url":"https://github.com/a/shop/pull/12","created_at":"2026-12-01T10:00:00Z","updated_at":"2026-12-05T10:00:00Z","user":{"login":"mia"},"labels":[{"name":"bug"}],"pull_request":{"merged_at":null}}`
	issue := strings.NewReplacer(`,"pull_request":{"merged_at":null}`, "", "pull/12", "issues/12", `{"login":"mia"}`, "null").Replace(item)
	var asked []string
	h, _, _ := services(t, map[string]http.HandlerFunc{
		"GET /github/search/issues": func(w http.ResponseWriter, r *http.Request) {
			asked = append(asked, r.URL.Query().Get("q"))
			say(`{"items":[`+item+`]}`)(w, r)
		},
		"GET /github/repos/a/shop/issues":             with(t, map[string]string{"state": "open"}, say(`[`+item+`,`+issue+`]`)),
		"GET /github/repos/a/shop/issues/12":          with(t, nil, say(item)),
		"GET /github/repos/a/shop/pulls/12/files":     with(t, nil, say(`[{"filename":"cart.go","status":"modified","additions":3,"deletions":1}]`)),
		"GET /github/repos/a/shop/issues/12/comments": with(t, map[string]string{"page": "2"}, say(`[{"body":"Seen too.","created_at":"2026-12-02T10:00:00Z","user":{"login":"ben"}}]`)),
	})
	t.Setenv("GITHUB_TOKEN", "k")
	for _, q := range []string{"", "login bug", "repo:a/shop login"} {
		if _, _, err := run(h, "github", q); err != nil {
			t.Fatal(err)
		}
	}
	want := "is:open involves:@me is:pull-request|is:open involves:@me is:issue|login bug involves:@me is:pull-request|login bug involves:@me is:issue|repo:a/shop login is:pull-request|repo:a/shop login is:issue"
	if got := strings.Join(asked, "|"); got != want {
		t.Error(got)
	}
	r, _, err := run(h, "github", "a/shop")
	if err != nil {
		t.Fatal(err)
	}
	pulls, issues, _ := strings.Cut(r.Answer, "### Open issues")
	holds(t, pulls, `[a/shop#12](https://github.com/a/shop/pull/12) Cart [beta] fails, by mia`)
	holds(t, issues, "https://github.com/a/shop/issues/12", "a deleted account")
	for _, q := range []string{"a/shop#12", "https://github.com/a/shop/pull/12/files"} {
		r, _, err = run(h, "github", q)
		if err != nil {
			t.Fatal(q, err)
		}
		holds(t, r.Answer, "It adds twice.", "labels: bug", "`cart.go`, modified, +3 -1", "the last 1 of 130", "**ben**, 2026-12-02", "Seen too.")
	}
	if _, _, err = run(h, "github", "https://example.com/a/shop"); err == nil {
		t.Error("another site was read")
	}
}
```

[ui/internal/connect/places_test.go, lines 55 to 96](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/places_test.go#L55-L96)

## See also

- [ui/internal/connect/places_test.go](../source/ui-connect-places-test.md)
