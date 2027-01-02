# useGitLab in ui/internal/connect/code.go

[Documentation](../README.md) · Source reference

## Signature

```
func useGitLab(ctx context.Context, _ *Hub, text string, emit func(string, any)) (result, error)
```

## Source

```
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
// … 24 more lines
```

[ui/internal/connect/code.go, lines 310 to 393](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go#L310-L393)

## See also

- [ui/internal/connect/code.go](../source/ui-connect-code.md)
