# services in ui/internal/connect/connect_test.go

[Documentation](../README.md) · Source reference

services starts one server that plays all of them, and a home without keys.

## Signature

```
func services(t *testing.T, answer map[string]http.HandlerFunc) (*Hub, *fake, string)
```

## Source

```
func services(t *testing.T, answer map[string]http.HandlerFunc) (*Hub, *fake, string) {
	t.Helper()
	mux := http.NewServeMux()
	for at, f := range answer {
		mux.HandleFunc(at, f)
	}
	srv := httptest.NewServer(mux)
	root := t.TempDir()
	t.Setenv("FENVYR_HOME", t.TempDir())
	t.Setenv("FENVYR_GALLERY", t.TempDir())
	for _, v := range []string{"ANTHROPIC_API_KEY", "OPENAI_API_KEY", "FIGMA_TOKEN", "GITHUB_TOKEN", "GITLAB_TOKEN", "NOTION_TOKEN", "SLACK_TOKEN"} {
		t.Setenv(v, "")
	}
	for name, at := range map[string]*string{"github": &githubAPI, "gitlab": &gitlabAPI, "notion": &notionAPI, "slack": &slackAPI} {
		old := *at
		*at = srv.URL + "/" + name
		t.Cleanup(func() { *at = old })
	}
	oldOpenAI, oldFigma, oldCanva, oldPoll := openaiAPI, figmaAPI, canvaAPI, canvaPoll
	openaiAPI, figmaAPI, canvaAPI, canvaPoll, testing_ = srv.URL+"/openai", srv.URL+"/figma", srv.URL+"/canva", time.Millisecond, srv.URL
	claudeOptions = []option.RequestOption{option.WithBaseURL(srv.URL + "/claude/"), option.WithMaxRetries(0)}
	t.Cleanup(func() {
		srv.Close()
		openaiAPI, figmaAPI, canvaAPI, canvaPoll, testing_, claudeOptions = oldOpenAI, oldFigma, oldCanva, oldPoll, "-", nil
	})
	f := &fake{}
	return Wrap(f, root, func(string) { t.Error("a page was opened") }), f, root
}
```

## Called from

- [ui/internal/connect/connect_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go)
- [ui/internal/connect/places_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/places_test.go)

[ui/internal/connect/connect_test.go, lines 35 to 62](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go#L35-L62)

## See also

- [ui/internal/connect/connect_test.go](../source/ui-connect-connect-test.md)
