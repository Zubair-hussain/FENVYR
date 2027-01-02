package browser

import (
	"io"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
	"time"
)

func TestAddress(t *testing.T) {
	for typed, want := range map[string]string{
		"example.com":           "https://example.com",
		"localhost:3000/a":      "http://localhost:3000/a",
		"http://127.0.0.1:8":    "http://127.0.0.1:8",
		"rust borrow checker":   "https://duckduckgo.com/?q=rust+borrow+checker",
		"error: no such thing":  "https://duckduckgo.com/?q=error%3A+no+such+thing",
		"file:///etc/passwd":    "",
		"javascript:alert(1)":   "",
		"data:text/html,x":      "",
		"chrome://settings":     "",
		"about:blank":           "",
		"  HTTPS://Example.com": "https://Example.com",
	} {
		got, err := Address(typed)
		if got != want || (want == "") != (err != nil) {
			t.Errorf("%q: got %q, %v; want %q", typed, got, err, want)
		}
	}
}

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
	until("First")
	do(Action{Do: "forward"})
	until("Next")

	tabs := func(n int) View {
		t.Helper()
		var v View
		for range 40 {
			if v = do(Action{Do: "look"}); len(v.Tabs) == n {
				return v
			}
			time.Sleep(100 * time.Millisecond)
		}
		t.Fatalf("%d tabs, want %d", len(v.Tabs), n)
		return v
	}
	one := tabs(1).Active
	do(Action{Do: "newtab", URL: site.URL})
	until("First")
	two := tabs(2).Active
	do(Action{Do: "switch", Tab: one})
	until("Next")
	do(Action{Do: "switch", Tab: two})
	until("First")
	// A link that asks for a new tab gets one, and it is shown.
	do(Action{Do: "open", URL: site.URL + "/blank"})
	do(Action{Do: "click", X: 50, Y: 50})
	three := tabs(3).Active
	until("Next")
	if three == two {
		t.Fatal("the new tab is not shown")
	}
	do(Action{Do: "close", Tab: three})
	tabs(2)
	do(Action{Do: "close", Tab: two})
	do(Action{Do: "close", Tab: one})
	if v := tabs(1); v.URL != "about:blank" || v.Active == one {
		t.Fatalf("closing the last tab left %q", v.URL)
	}
}
