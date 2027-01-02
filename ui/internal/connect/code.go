package connect

import (
	"context"
	"errors"
	"fmt"
	"net/url"
	"regexp"
	"slices"
	"strconv"
	"strings"
)

var (
	githubAPI = "https://api.github.com"
	gitlabAPI = "https://gitlab.com/api/v4"
)

var github = &Service{
	Name: "github", Title: "GitHub", About: "Shows your open issues and pull requests, or reads one with its comments", Args: "[owner/name | owner/name#12 | link | words]",
	How: "On GitHub, generate a fine-grained personal access token. Give it read access to Issues and to Pull requests, and nothing else.", Link: "https://github.com/settings/personal-access-tokens/new",
	Fields: []Field{{"key", "Personal access token", true}}, env: "GITHUB_TOKEN",
	connect: func(ctx context.Context, _ *Hub, with map[string]string, tell func(string)) error {
		tell("checking the token")
		var me struct{ Login string }
		return getJSON(ctx, "GitHub", githubAPI+"/user", githubHead(with["key"]), &me)
	},
}

var gitlab = &Service{
	Name: "gitlab", Title: "GitLab", About: "Shows your open issues and merge requests, or reads one with its comments", Args: "[group/name | group/name#12 | group/name!12 | link | words]",
	How: "On gitlab.com, generate a personal access token with the scope read_api, and nothing else. GitLab on a server of your own is not supported yet.", Link: "https://gitlab.com/-/user_settings/personal_access_tokens",
	Fields: []Field{{"key", "Personal access token", true}}, env: "GITLAB_TOKEN",
	connect: func(ctx context.Context, _ *Hub, with map[string]string, tell func(string)) error {
		tell("checking the token")
		var me struct{ Username string }
		return getJSON(ctx, "GitLab", gitlabAPI+"/user", bearer(with["key"]), &me)
	},
}

// bearer is the header that Go itself drops when an answer leads to another site.
func bearer(key string) map[string]string { return map[string]string{"Authorization": "Bearer " + key} }

func githubHead(key string) map[string]string {
	h := bearer(key)
	h["Accept"], h["X-GitHub-Api-Version"] = "application/vnd.github+json", "2026-03-10"
	return h
}

/* ---------- What both have in common ---------- */

// entry is an issue, or a request to merge a change.
type entry struct {
	place, title, link, state, author, made, changed, body string
	labels                                                 []string
	merge                                                  bool
}

type comment struct{ author, made, text string }

func day(t string) string { return t[:min(10, len(t))] }

// cut shortens a text without breaking a letter.
func cut(s string, most int) string {
	if s = strings.TrimSpace(s); len(s) <= most {
		return s
	}
	return strings.ToValidUTF8(s[:most], "") + "\n\n(cut here, it is longer)"
}

// label puts a text from a service on one line.
func label(s string) string {
	return strings.ReplaceAll(strings.Join(strings.Fields(s), " "), "`", "'")
}

// linked is a link with a text that cannot end it early.
func linked(s, url string) string {
	return "[" + strings.NewReplacer("[", "(", "]", ")").Replace(label(s)) + "](" + strings.NewReplacer("(", "%28", ")", "%29").Replace(url) + ")"
}

func listed(title string, all []entry) string {
	var b strings.Builder
	fmt.Fprintf(&b, "### %s\n\n", title)
	if len(all) == 0 {
		b.WriteString("None.\n")
	}
	for _, e := range all {
		fmt.Fprintf(&b, "- %s %s, by %s, changed %s\n", linked(e.place, e.link), label(e.title), label(e.author), day(e.changed))
	}
	return b.String()
}

func (e entry) whole(files []string, moreFiles bool, said []comment, total int) string {
	var b strings.Builder
	fmt.Fprintf(&b, "### %s\n\n%s, %s, by %s on %s", label(e.title), linked(e.place, e.link), e.state, label(e.author), day(e.made))
	if len(e.labels) > 0 {
		fmt.Fprintf(&b, ", labels: %s", label(strings.Join(e.labels, ", ")))
	}
	b.WriteString("\n\n")
	if t := cut(e.body, 12000); t != "" {
		b.WriteString(t + "\n\n")
	}
	if len(files) > 0 {
		b.WriteString("**Changed files**\n\n")
		for _, f := range files {
			b.WriteString("- " + f + "\n")
		}
		if moreFiles {
			b.WriteString("- and more\n")
		}
		b.WriteString("\n")
	}
	if len(said) > 0 {
		b.WriteString("**Comments**")
		if total > len(said) {
			fmt.Fprintf(&b, ", the last %d of %d", len(said), total)
		}
		b.WriteString("\n\n")
		for _, c := range said {
			fmt.Fprintf(&b, "**%s**, %s\n\n%s\n\n", label(c.author), day(c.made), cut(c.text, 3000))
		}
	}
	return strings.TrimSpace(b.String())
}

/* ---------- GitHub ---------- */

type githubItem struct {
	Number   int
	Title    string
	State    string
	Body     string
	Comments int
	Draft    bool
	Link     string `json:"html_url"`
	Made     string `json:"created_at"`
	Changed  string `json:"updated_at"`
	User     struct{ Login string }
	Labels   []struct{ Name string }
	Pull     *struct {
		Merged string `json:"merged_at"`
	} `json:"pull_request"`
}

func (i githubItem) entry() entry {
	e := entry{title: i.Title, link: i.Link, state: i.State, author: i.User.Login, made: i.Made, changed: i.Changed, body: i.Body, merge: i.Pull != nil}
	if m := githubLink.FindStringSubmatch(i.Link); m != nil {
		e.place = m[1] + "#" + strconv.Itoa(i.Number)
	}
	if e.author == "" {
		e.author = "a deleted account"
	}
	if i.Pull != nil && i.Pull.Merged != "" {
		e.state = "merged"
	} else if i.Draft {
		e.state += " draft"
	}
	for _, l := range i.Labels {
		e.labels = append(e.labels, l.Name)
	}
	return e
}

var (
	githubLink  = regexp.MustCompile(`^https://(?:www\.)?github\.com/([\w.-]+/[\w.-]+)(?:/(?:issues|pull)/(\d+))?`)
	githubShort = regexp.MustCompile(`^([\w.-]+/[\w.-]+)(?:#(\d+))?$`)
	scoped      = regexp.MustCompile(`(?:^|\s)-?(?:repo|org|user|author|assignee|involves|mentions):`)
)

func useGitHub(ctx context.Context, _ *Hub, text string, emit func(string, any)) (result, error) {
	head := githubHead(keys(github)["key"])
	m := githubLink.FindStringSubmatch(text)
	if m == nil {
		m = githubShort.FindStringSubmatch(text)
	}
	switch {
	case m == nil && strings.HasPrefix(text, "https://"):
		return result{}, errors.New("paste a link of a repository, an issue or a pull request on github.com")
	case m == nil:
		// Without a place in it, a search would go through all of GitHub.
		words := text
		if words == "" {
			words = "is:open"
		}
		if !scoped.MatchString(words) {
			words += " involves:@me"
		}
		emit("progress", "asking GitHub")
		find := func(kind string) ([]entry, error) {
			var got struct{ Items []githubItem }
			err := getJSON(ctx, "GitHub", githubAPI+"/search/issues?per_page=30&sort=updated&q="+url.QueryEscape(words+" "+kind), head, &got)
			return githubEntries(got.Items), err
		}
		pulls, err := find("is:pull-request")
		if err != nil {
			return result{}, err
		}
		issues, err := find("is:issue")
		return result{Answer: listed("Pull requests", pulls) + "\n" + listed("Issues", issues)}, err
	case m[2] == "":
		emit("progress", "reading "+m[1])
		var got []githubItem
		if err := getJSON(ctx, "GitHub", githubAPI+"/repos/"+m[1]+"/issues?state=open&sort=updated&per_page=60", head, &got); err != nil {
			return result{}, err
		}
		var pulls, issues []entry
		for _, e := range githubEntries(got) {
			if e.merge {
				pulls = append(pulls, e)
			} else {
				issues = append(issues, e)
			}
		}
		out := listed("Open pull requests in "+m[1], pulls) + "\n" + listed("Open issues in "+m[1], issues)
		if len(got) == 60 {
			out += "\nThese are the 60 that changed last. There may be more."
		}
		return result{Answer: out}, nil
	}
	emit("progress", "reading "+m[1]+"#"+m[2])
	at := githubAPI + "/repos/" + m[1]
	var item githubItem
	if err := getJSON(ctx, "GitHub", at+"/issues/"+m[2], head, &item); err != nil {
		return result{}, err
	}
	var files []string
	more := false
	if item.Pull != nil {
		var got []struct {
			Filename, Status     string
			Additions, Deletions int
		}
		if err := getJSON(ctx, "GitHub", at+"/pulls/"+m[2]+"/files?per_page=100", head, &got); err != nil {
			return result{}, err
		}
		more = len(got) == 100
		for _, f := range got {
			files = append(files, fmt.Sprintf("`%s`, %s, +%d -%d", label(f.Filename), f.Status, f.Additions, f.Deletions))
		}
	}
	var said []comment
	if item.Comments > 0 {
		var got []struct {
			Body string
			Made string `json:"created_at"`
			User struct{ Login string }
		}
		// The oldest come first, so the last page has the newest.
		page := strconv.Itoa((item.Comments + 99) / 100)
		if err := getJSON(ctx, "GitHub", at+"/issues/"+m[2]+"/comments?per_page=100&page="+page, head, &got); err != nil {
			return result{}, err
		}
		for _, c := range got[max(0, len(got)-20):] {
			said = append(said, comment{c.User.Login, c.Made, c.Body})
		}
	}
	return result{Answer: item.entry().whole(files, more, said, item.Comments)}, nil
}

func githubEntries(all []githubItem) (out []entry) {
	for _, i := range all {
		out = append(out, i.entry())
	}
	return out
}

/* ---------- GitLab ---------- */

type gitlabItem struct {
	Title, State, Description string
	Draft                     bool
	Labels                    []string
	Notes                     int    `json:"user_notes_count"`
	Link                      string `json:"web_url"`
	Made                      string `json:"created_at"`
	Changed                   string `json:"updated_at"`
	Author                    struct{ Username string }
	References                struct{ Full string }
}

func (i gitlabItem) entry() entry {
	e := entry{place: i.References.Full, title: i.Title, link: i.Link, state: i.State, author: i.Author.Username, made: i.Made, changed: i.Changed, body: i.Description, labels: i.Labels}
	if i.Draft {
		e.state += " draft"
	}
	return e
}

var (
	gitlabLink  = regexp.MustCompile(`^https://gitlab\.com/((?:[\w.-]+/)+?[\w.-]+?)(?:/-/(issues|work_items|merge_requests)/(\d+).*|/-/.*|[?#].*|/)?$`)
	gitlabShort = regexp.MustCompile(`^((?:[\w.-]+/)+[\w.-]+)(?:([#!])(\d+))?$`)
)

// gitlabPlace finds the project, and the kind and number of what is in it.
func gitlabPlace(text string) (project, kind, number string, ok bool) {
	m := gitlabLink.FindStringSubmatch(text)
	if m == nil {
		m = gitlabShort.FindStringSubmatch(text)
	}
	if m == nil {
		return "", "", "", false
	}
	kind = "issues"
	if m[2] == "!" || m[2] == "merge_requests" {
		kind = "merge_requests"
	}
	return m[1], kind, m[3], true
}

func useGitLab(ctx context.Context, _ *Hub, text string, emit func(string, any)) (result, error) {
	head := bearer(keys(gitlab)["key"])
	project, kind, number, ok := gitlabPlace(text)
	if !ok && strings.HasPrefix(text, "https://") {
		return result{}, errors.New("paste a link of a project, an issue or a merge request on gitlab.com")
	}
	find := func(at, with string) ([]entry, error) {
		var got []gitlabItem
		err := getJSON(ctx, "GitLab", gitlabAPI+at+"?per_page=30&order_by=updated_at"+with, head, &got)
		var out []entry
		for _, i := range got {
			out = append(out, i.entry())
		}
		return out, err
	}
	if number == "" {
		at, with, where := "", "&state=opened", " in "+project
		switch {
		case ok:
			emit("progress", "reading "+project)
			at = "/projects/" + url.PathEscape(project)
		case text == "":
			emit("progress", "asking GitLab")
			with, where = with+"&scope=assigned_to_me", " assigned to you"
		default:
			emit("progress", "asking GitLab")
			with, where = "&scope=created_by_me&search="+url.QueryEscape(text), " you made with these words"
		}
		merges, err := find(at+"/merge_requests", with)
		if err != nil {
			return result{}, err
		}
		issues, err := find(at+"/issues", with)
		return result{Answer: listed("Merge requests"+where, merges) + "\n" + listed("Issues"+where, issues)}, err
	}
	emit("progress", "reading number "+number+" in "+project)
	at := gitlabAPI + "/projects/" + url.PathEscape(project) + "/" + kind + "/" + number
	var item gitlabItem
	if err := getJSON(ctx, "GitLab", at, head, &item); err != nil {
		return result{}, err
	}
	var files []string
	more := false
	if kind == "merge_requests" {
		var got []struct {
			Path    string `json:"new_path"`
			New     bool   `json:"new_file"`
			Renamed bool   `json:"renamed_file"`
			Deleted bool   `json:"deleted_file"`
		}
		if err := getJSON(ctx, "GitLab", at+"/diffs?per_page=100", head, &got); err != nil {
			return result{}, err
		}
		more = len(got) == 100
		for _, f := range got {
			what := "modified"
			switch {
			case f.New:
				what = "added"
			case f.Deleted:
				what = "removed"
			case f.Renamed:
				what = "renamed"
			}
			files = append(files, fmt.Sprintf("`%s`, %s", label(f.Path), what))
		}
	}
	var said []comment
	if item.Notes > 0 {
		var got []struct {
			Body   string
			Made   string `json:"created_at"`
			Author struct{ Username string }
		}
		if err := getJSON(ctx, "GitLab", at+"/notes?activity_filter=only_comments&sort=desc&per_page=20", head, &got); err != nil {
			return result{}, err
		}
		slices.Reverse(got)
		for _, c := range got {
			said = append(said, comment{c.Author.Username, c.Made, c.Body})
		}
	}
	return result{Answer: item.entry().whole(files, more, said, item.Notes)}, nil
}
