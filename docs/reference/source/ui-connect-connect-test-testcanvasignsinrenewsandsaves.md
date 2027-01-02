# TestCanvaSignsInRenewsAndSaves in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestCanvaSignsInRenewsAndSaves(t *testing.T)
```

## Source

```
func TestCanvaSignsInRenewsAndSaves(t *testing.T) {
	var forms []url.Values
	var at string
	token := func(w http.ResponseWriter, r *http.Request) {
		_ = r.ParseForm()
		forms = append(forms, r.PostForm)
		if id, pass, _ := r.BasicAuth(); id != "me" || pass != "shh" {
			refuse(401, `{}`)(w, r)
			return
		}
		say(fmt.Sprintf(`{"access_token":"a%d","refresh_token":"r%d","expires_in":14400}`, len(forms), len(forms)))(w, r)
	}
	asked := 0
	h, _, _ := services(t, map[string]http.HandlerFunc{
		"POST /canva/oauth/token": token,
		"GET /canva/designs": func(w http.ResponseWriter, r *http.Request) {
			if r.Header.Get("Authorization") != fmt.Sprintf("Bearer a%d", len(forms)) {
				t.Error("an old token was used:", r.Header.Get("Authorization"))
			}
			say(`{"items":[{"id":"DAFabc123","title":"Poster","updated_at":1700000000}]}`)(w, r)
		},
		"POST /canva/exports": say(`{"job":{"id":"j1","status":"in_progress"}}`),
		"GET /canva/exports/j1": func(w http.ResponseWriter, r *http.Request) {
			if asked++; asked < 3 {
				say(`{"job":{"id":"j1","status":"in_progress"}}`)(w, r)
				return
			}
			say(`{"job":{"id":"j1","status":"success","urls":["`+at+`/poster.png"]}}`)(w, r)
		},
		"GET /poster.png": say(picture),
	})
	at = testing_
	old := canvaPort
	canvaPort = "39417"
	defer func() { canvaPort = old }()
	// The user's browser: first somebody else's answer, then the real one.
	h.open = func(page string) {
		go func() {
			u, _ := url.Parse(page)
			q := u.Query()
			for state, want := range map[string]int{"forged": 403} {
				if res, err := http.Get(q.Get("redirect_uri") + "?code=evil&state=" + state); err != nil || res.StatusCode != want {
					t.Error("a forged answer was accepted", err)
				}
			}
			if q.Get("code_challenge_method") != "S256" || q.Get("code_challenge") == "" {
				t.Error("no proof was sent along")
			}
			_, _ = http.Get(q.Get("redirect_uri") + "?code=real&state=" + url.QueryEscape(q.Get("state")))
		}()
	}
	if err := join(h, "canva", map[string]any{"id": "me", "secret": "shh"}); err != nil {
		t.Fatal(err)
	}
	if len(forms) != 1 || forms[0].Get("code") != "real" || len(forms[0].Get("code_verifier")) < 43 {
		t.Fatalf("%v", forms)
	}
	if r, _, err := run(h, "canva", "poster"); err != nil || !strings.Contains(r.Answer, "DAFabc123") || len(forms) != 1 {
		t.Error(r, err)
	}
// … 15 more lines
```

[ui/internal/connect/connect_test.go, lines 353 to 427](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go#L353-L427)

## See also

- [ui/internal/connect/connect_test.go](../source/ui-connect-connect-test.md)
