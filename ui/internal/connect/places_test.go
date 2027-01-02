package connect

import (
	"fmt"
	"net/http"
	"net/http/httptest"
	"net/url"
	"strings"
	"testing"
)

// with checks the key and the question before it answers.
func with(t *testing.T, want map[string]string, then http.HandlerFunc) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		if got := r.Header.Get("Authorization"); got != "Bearer k" {
			t.Errorf("%s came with %q", r.URL.Path, got)
		}
		for k, v := range want {
			if got := r.URL.Query().Get(k); got != v {
				t.Errorf("%s: %s is %q, not %q", r.URL.Path, k, got, v)
			}
		}
		then(w, r)
	}
}

func holds(t *testing.T, answer string, parts ...string) {
	t.Helper()
	for _, p := range parts {
		if !strings.Contains(answer, p) {
			t.Errorf("%q is missing in:\n%s", p, answer)
		}
	}
}

func TestEachNewServiceChecksItsKey(t *testing.T) {
	no := refuse(401, `{"message":"bad key"}`)
	h, _, _ := services(t, map[string]http.HandlerFunc{
		"GET /github/user": no, "GET /gitlab/user": no, "GET /notion/users/me": no, "GET /slack/auth.test": say(`{"ok":false,"error":"invalid_auth"}`)})
	for _, s := range []*Service{github, gitlab, notion, slack} {
		if err := join(h, s.Name, map[string]any{"key": "wrong"}); err == nil || !strings.Contains(err.Error(), "did not accept the key") || keys(s) != nil {
			t.Errorf("%s: %v", s.Name, err)
		}
	}
	h, _, _ = services(t, map[string]http.HandlerFunc{
		"GET /github/user": with(t, nil, say(`{"login":"a"}`)), "GET /gitlab/user": with(t, nil, say(`{"username":"a"}`)),
		"GET /notion/users/me": with(t, nil, say(`{"id":"a"}`)), "GET /slack/auth.test": with(t, nil, say(`{"ok":true}`))})
	for _, s := range []*Service{github, gitlab, notion, slack} {
		if err := join(h, s.Name, map[string]any{"key": "k"}); err != nil || keys(s)["key"] != "k" {
			t.Errorf("%s: %v", s.Name, err)
		}
	}
}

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

func TestKeysDoNotFollowToAnotherSite(t *testing.T) {
	other := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Header.Get("Authorization") != "" || r.Header.Get("X-Figma-Token") != "" {
			t.Error("a key went to another site")
		}
		say(`{}`)(w, r)
	}))
	defer other.Close()
	u, _ := url.Parse(other.URL)
	first := httptest.NewServer(http.RedirectHandler("http://localhost:"+u.Port(), http.StatusFound))
	defer first.Close()
	res, err := fetch(t.Context(), "X", "GET", first.URL, map[string]string{"Authorization": "Bearer k", "X-Figma-Token": "k"}, nil)
	if err != nil {
		t.Fatal(err)
	}
	res.Body.Close()
}
