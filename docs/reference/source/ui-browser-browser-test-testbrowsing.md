# TestBrowsing in ui/internal/browser/browser_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func TestBrowsing(t *testing.T)
```

## Source

```
func TestBrowsing(t *testing.T) {
	if Find() == "" {
		t.Skip("no browser installed")
	}
	site := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "text/html")
		if r.URL.Path == "/next" {
			_, _ = io.WriteString(w, "<title>Next</title><p>second page</p>")
			return
		}
		if r.URL.Path == "/blank" {
			_, _ = io.WriteString(w, `<title>Blank</title><body style="margin:0"><a href="/next" target="_blank" style="display:block;height:100px">go</a>`)
			return
		}
		_, _ = io.WriteString(w, `<title>First</title><body style="margin:0;height:4000px"><a href="/next" style="display:block;height:100px">go</a>
<input style="display:block;height:100px;width:300px" oninput="document.title=this.value">
<script>onscroll=()=>document.title='scrolled'</script>`)
	}))
	defer site.Close()
	b := &Browser{Profile: t.TempDir()}
	defer b.Close()
	do := func(a Action) View {
		t.Helper()
		v, err := b.Do(a)
		if err != nil {
			t.Fatalf("%s: %v", a.Do, err)
		}
		return v
	}
	until := func(title string) {
		t.Helper()
		var v View
		for range 40 {
			if v = do(Action{Do: "look"}); v.Title == title {
				return
			}
			time.Sleep(100 * time.Millisecond)
		}
		t.Fatalf("title is %q, want %q", v.Title, title)
	}
	v := do(Action{Do: "open", URL: site.URL, Width: 800, Height: 600})
	until("First")
	if len(v.Image) < 2 || v.Image[0] != 0xff || v.Image[1] != 0xd8 {
		t.Fatal("no JPEG picture of the page")
	}
	do(Action{Do: "click", X: 50, Y: 150})
	do(Action{Do: "type", Text: "typed"})
	until("typed")
	do(Action{Do: "scroll", X: 400, Y: 400, DY: 900})
	until("scrolled")
	do(Action{Do: "reload"})
	do(Action{Do: "scroll", X: 400, Y: 400, DY: -9000})
	do(Action{Do: "open", URL: site.URL})
	until("First")
	do(Action{Do: "click", X: 50, Y: 50})
	until("Next")
	if got := do(Action{Do: "read"}).Text; !strings.Contains(got, "second page") {
		t.Fatalf("text is %q", got)
	}
	do(Action{Do: "back"})
// … 40 more lines
```

[ui/internal/browser/browser_test.go, lines 33 to 132](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser_test.go#L33-L132)

## See also

- [ui/internal/browser/browser_test.go](../source/ui-browser-browser-test.md)
