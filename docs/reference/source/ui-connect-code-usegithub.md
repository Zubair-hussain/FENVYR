# useGitHub in ui/internal/connect/code.go

[Documentation](../README.md) · Source reference

## Signature

```
func useGitHub(ctx context.Context, _ *Hub, text string, emit func(string, any)) (result, error)
```

## Source

```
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
// … 29 more lines
```

[ui/internal/connect/code.go, lines 170 to 258](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go#L170-L258)

## See also

- [ui/internal/connect/code.go](../source/ui-connect-code.md)
