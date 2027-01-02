package browser

import (
	"encoding/json"
	"errors"
	"io"
	"net/http"
	"slices"
	"time"
)

// Tab is one open page.
type Tab struct {
	ID    string `json:"id"`
	Title string `json:"title"`
	URL   string `json:"url"`
}

// More tabs than this are closed again, so a page cannot fill the computer.
const maxTabs = 20

type target struct {
	Tab
	Type   string `json:"type"`
	Socket string `json:"webSocketDebuggerUrl"`
}

// ask uses the browser's own list of tabs.
func (b *Browser) ask(method, path string, out any) error {
	req, err := http.NewRequest(method, "http://127.0.0.1:"+b.port+"/json/"+path, nil)
	if err != nil {
		return err
	}
	res, err := (&http.Client{Timeout: 5 * time.Second}).Do(req)
	if err != nil {
		return err
	}
	defer res.Body.Close()
	if res.StatusCode != http.StatusOK {
		return errors.New("the browser refused: " + res.Status)
	}
	if out == nil {
		return nil
	}
	return json.NewDecoder(io.LimitReader(res.Body, 4<<20)).Decode(out)
}

func (b *Browser) pages() (map[string]target, error) {
	var all []target
	if err := b.ask(http.MethodGet, "list", &all); err != nil {
		return nil, err
	}
	out := map[string]target{}
	for _, t := range all {
		if t.Type == "page" {
			out[t.ID] = t
		}
	}
	return out, nil
}

// sync matches our tabs with the browser's. A tab that a page opened is shown,
// and when the shown tab is gone its neighbour takes its place.
func (b *Browser) sync() error {
	now, err := b.pages()
	if err != nil {
		return err
	}
	at := max(slices.Index(b.order, b.active), 0)
	b.order = slices.DeleteFunc(b.order, func(id string) bool { _, ok := now[id]; return !ok })
	opened := ""
	for id := range now {
		if slices.Contains(b.order, id) {
			continue
		}
		if len(b.order) >= maxTabs {
			_ = b.ask(http.MethodGet, "close/"+id, nil)
			continue
		}
		b.order = append(b.order, id)
		opened = id
	}
	switch {
	case opened != "":
		return b.show(opened, now)
	case len(b.order) == 0:
		return b.newTab()
	case !slices.Contains(b.order, b.active):
		return b.show(b.order[min(at, len(b.order)-1)], now)
	case b.s == nil:
		return b.show(b.active, now)
	}
	return nil
}

// show connects to a tab and brings it to the front.
func (b *Browser) show(id string, now map[string]target) error {
	t, ok := now[id]
	if !ok || !slices.Contains(b.order, id) {
		return errors.New("that tab is closed")
	}
	if id == b.active && b.s != nil {
		return nil
	}
	s, err := dial(t.Socket)
	if err != nil {
		return err
	}
	b.drop()
	b.s, b.active = s, id
	return b.ask(http.MethodGet, "activate/"+id, nil)
}

func (b *Browser) newTab() error {
	if len(b.order) >= maxTabs {
		return errors.New("close a tab first: 20 are open")
	}
	var t target
	if err := b.ask(http.MethodPut, "new?about:blank", &t); err != nil {
		return err
	}
	b.order = append(b.order, t.ID)
	return b.show(t.ID, map[string]target{t.ID: t})
}

func (b *Browser) closeTab(id string) error {
	if !slices.Contains(b.order, id) {
		return nil
	}
	// The browser ends with its last tab, so a blank one is opened first.
	if len(b.order) == 1 {
		if err := b.newTab(); err != nil {
			return err
		}
	}
	at := slices.Index(b.order, id)
	if err := b.ask(http.MethodGet, "close/"+id, nil); err != nil {
		return err
	}
	b.order = slices.Delete(b.order, at, at+1)
	if id != b.active {
		return nil
	}
	b.drop()
	now, err := b.pages()
	if err != nil {
		return err
	}
	return b.show(b.order[min(at, len(b.order)-1)], now)
}

// tabs lists them in the order they were opened.
func (b *Browser) tabs() []Tab {
	now, err := b.pages()
	if err != nil {
		return nil
	}
	var out []Tab
	for _, id := range b.order {
		if t, ok := now[id]; ok {
			if t.URL == "about:blank" {
				t.Title, t.URL = "", ""
			}
			out = append(out, t.Tab)
		}
	}
	return out
}

// drop leaves the shown tab; the size has to be set again on the next one.
func (b *Browser) drop() {
	if b.s != nil {
		_ = b.s.conn.Close()
	}
	b.s, b.width, b.height = nil, 0, 0
}
