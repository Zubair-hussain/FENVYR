// Package browser is Fenvyr's own browser: Edge, Chrome or Chromium without a
// window, with a profile of its own, driven over the DevTools protocol.
package browser

import (
	"encoding/json"
	"errors"
	"net/url"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strconv"
	"strings"
	"sync"
	"time"
)

// Browser starts when it is first used. The zero value with a Profile is ready.
type Browser struct {
	// Profile is the folder for cookies and history, apart from the user's own.
	Profile string

	mu            sync.Mutex
	cmd           *exec.Cmd
	s             *socket
	id            int
	width, height int
	port          string
	active        string   // the tab that is shown
	order         []string // all tabs, oldest first
}

// Action is one thing to do in the page.
type Action struct {
	Do     string  `json:"do"` // open, back, forward, reload, click, scroll, type, key, read, look, newtab, switch, close
	URL    string  `json:"url"`
	X      float64 `json:"x"`
	Y      float64 `json:"y"`
	DX     float64 `json:"dx"`
	DY     float64 `json:"dy"`
	Text   string  `json:"text"`
	Key    string  `json:"key"`
	Width  int     `json:"width"`
	Height int     `json:"height"`
	Tab    string  `json:"tab"`
}

// View is what the page looks like after an action.
type View struct {
	URL    string `json:"url"`
	Title  string `json:"title"`
	Image  []byte `json:"image"` // JPEG
	Width  int    `json:"width"`
	Height int    `json:"height"`
	Text   string `json:"text,omitempty"`
	Tabs   []Tab  `json:"tabs"`
	Active string `json:"active"`
}

// Find returns a browser that is installed, or "".
func Find() string {
	var at []string
	switch runtime.GOOS {
	case "windows":
		for _, root := range []string{os.Getenv("ProgramFiles(x86)"), os.Getenv("ProgramFiles"), os.Getenv("LOCALAPPDATA")} {
			if root != "" {
				at = append(at, filepath.Join(root, "Microsoft", "Edge", "Application", "msedge.exe"), filepath.Join(root, "Google", "Chrome", "Application", "chrome.exe"))
			}
		}
	case "darwin":
		at = []string{"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge", "/Applications/Chromium.app/Contents/MacOS/Chromium"}
	default:
		for _, name := range []string{"google-chrome", "chromium", "chromium-browser", "microsoft-edge"} {
			if p, err := exec.LookPath(name); err == nil && filepath.IsAbs(p) {
				at = append(at, p)
			}
		}
	}
	for _, p := range at {
		if st, err := os.Stat(p); err == nil && !st.IsDir() {
			return p
		}
	}
	return ""
}

// Address turns what was typed into an address. Only web pages can be opened,
// so the page cannot be used to read files on this computer.
func Address(typed string) (string, error) {
	t := strings.TrimSpace(typed)
	if t == "" {
		return "", errors.New("write an address, or words to search for")
	}
	low := strings.ToLower(t)
	if !strings.Contains(low, "://") {
		host, _, _ := strings.Cut(low, "/")
		name, port, hasPort := strings.Cut(host, ":")
		_, notPort := strconv.Atoi(port)
		switch {
		case strings.ContainsAny(t, " \t") || hasPort && notPort != nil && port != "":
			if hasPort && !strings.ContainsAny(t, " \t") {
				return "", errors.New("only web pages can be opened")
			}
			return "https://duckduckgo.com/?q=" + url.QueryEscape(t), nil
		case name == "localhost" || name == "127.0.0.1":
			t = "http://" + t
		case strings.Contains(name, "."):
			t = "https://" + t
		default:
			return "https://duckduckgo.com/?q=" + url.QueryEscape(t), nil
		}
	}
	u, err := url.Parse(t)
	if err != nil || (u.Scheme != "http" && u.Scheme != "https") || u.Host == "" {
		return "", errors.New("only web pages can be opened")
	}
	return u.String(), nil
}

func (b *Browser) start() error {
	if b.cmd != nil {
		if b.sync() == nil {
			return nil
		}
		b.stop()
	}
	path := Find()
	if path == "" {
		return errors.New("install Microsoft Edge, Google Chrome or Chromium to use the browser")
	}
	if err := os.MkdirAll(b.Profile, 0o700); err != nil {
		return err
	}
	note := filepath.Join(b.Profile, "DevToolsActivePort")
	_ = os.Remove(note)
	// The port is picked by the browser and listens on this computer only. Web
	// pages cannot use it: the browser refuses connections that name an origin.
	cmd := exec.Command(path, "--headless=new", "--remote-debugging-port=0", "--user-data-dir="+b.Profile,
		"--no-first-run", "--no-default-browser-check", "--disable-sync", "--disable-extensions", "--mute-audio", "about:blank")
	if err := cmd.Start(); err != nil {
		return err
	}
	b.cmd = cmd
	for end := time.Now().Add(20 * time.Second); time.Now().Before(end); time.Sleep(100 * time.Millisecond) {
		raw, err := os.ReadFile(note)
		if err != nil {
			continue
		}
		port, _, _ := strings.Cut(string(raw), "\n")
		b.port = strings.TrimSpace(port)
		if b.sync() == nil && b.s != nil {
			return nil
		}
	}
	b.stop()
	return errors.New("the browser did not start")
}

// call sends one command and waits for its answer. Events are skipped.
func (b *Browser) call(method string, params map[string]any, out any) error {
	b.id++
	msg, err := json.Marshal(map[string]any{"id": b.id, "method": method, "params": params})
	if err != nil {
		return err
	}
	_ = b.s.conn.SetDeadline(time.Now().Add(20 * time.Second))
	if err := b.s.write(1, msg); err != nil {
		b.drop()
		return errors.New("the tab stopped. Try again")
	}
	for {
		raw, err := b.s.read()
		if err != nil {
			b.drop()
			return errors.New("the tab stopped. Try again")
		}
		var r struct {
			ID     int             `json:"id"`
			Result json.RawMessage `json:"result"`
			Error  *struct {
				Message string `json:"message"`
			} `json:"error"`
		}
		if json.Unmarshal(raw, &r) != nil || r.ID != b.id {
			continue
		}
		if r.Error != nil {
			return errors.New(r.Error.Message)
		}
		if out != nil {
			return json.Unmarshal(r.Result, out)
		}
		return nil
	}
}

func (b *Browser) value(script string) string {
	var r struct {
		Result struct {
			Value string `json:"value"`
		} `json:"result"`
	}
	_ = b.call("Runtime.evaluate", map[string]any{"expression": script, "returnByValue": true}, &r)
	return r.Result.Value
}

var keys = map[string]int{"Enter": 13, "Backspace": 8, "Tab": 9, "Escape": 27, "Delete": 46, "ArrowLeft": 37, "ArrowUp": 38, "ArrowRight": 39, "ArrowDown": 40, "PageUp": 33, "PageDown": 34, "Home": 36, "End": 35}

// Do carries out one action and returns how the page looks then.
func (b *Browser) Do(a Action) (View, error) {
	b.mu.Lock()
	defer b.mu.Unlock()
	var address string
	if a.Do == "open" || a.Do == "newtab" && a.URL != "" {
		var err error
		if address, err = Address(a.URL); err != nil {
			return View{}, err
		}
	}
	if err := b.start(); err != nil {
		return View{}, err
	}
	if a.Width == 0 || a.Height == 0 {
		a.Width, a.Height = b.width, b.height
	}
	var err error
	switch a.Do {
	case "newtab":
		err = b.newTab()
	case "switch":
		var now map[string]target
		if now, err = b.pages(); err == nil {
			err = b.show(a.Tab, now)
		}
	case "close":
		err = b.closeTab(a.Tab)
	}
	if err == nil {
		err = b.size(a.Width, a.Height)
	}
	if err != nil {
		return View{}, err
	}
	if a.Do == "newtab" && address != "" {
		a.Do = "open"
	}
	switch a.Do {
	case "newtab", "switch", "close":
	case "open":
		var r struct {
			Error string `json:"errorText"`
		}
		if err = b.call("Page.navigate", map[string]any{"url": address}, &r); err == nil && r.Error != "" {
			err = errors.New("that page could not be opened: " + r.Error)
		}
	case "back", "forward":
		err = b.move(a.Do == "back")
	case "reload":
		err = b.call("Page.reload", nil, nil)
	case "click":
		for _, kind := range []string{"mousePressed", "mouseReleased"} {
			if err == nil {
				err = b.call("Input.dispatchMouseEvent", map[string]any{"type": kind, "x": a.X, "y": a.Y, "button": "left", "clickCount": 1}, nil)
			}
		}
	case "scroll":
		err = b.call("Input.dispatchMouseEvent", map[string]any{"type": "mouseWheel", "x": a.X, "y": a.Y, "deltaX": a.DX, "deltaY": a.DY}, nil)
	case "type":
		err = b.call("Input.insertText", map[string]any{"text": a.Text}, nil)
	case "key":
		code, ok := keys[a.Key]
		if !ok {
			return View{}, errors.New("that key cannot be sent")
		}
		down := map[string]any{"type": "keyDown", "key": a.Key, "windowsVirtualKeyCode": code}
		if a.Key == "Enter" {
			down["text"] = "\r"
		}
		if err = b.call("Input.dispatchKeyEvent", down, nil); err == nil {
			err = b.call("Input.dispatchKeyEvent", map[string]any{"type": "keyUp", "key": a.Key, "windowsVirtualKeyCode": code}, nil)
		}
	case "read", "look":
	default:
		return View{}, errors.New("unknown action")
	}
	if err != nil {
		return View{}, err
	}
	// A moment for the page to answer; the window keeps looking afterwards.
	if a.Do != "look" && a.Do != "read" {
		time.Sleep(250 * time.Millisecond)
	}
	// A click may have opened a tab, which is then the one to show.
	if err := b.sync(); err != nil {
		return View{}, err
	}
	if err := b.size(a.Width, a.Height); err != nil {
		return View{}, err
	}
	return b.view(a.Do == "read")
}

func (b *Browser) size(w, h int) error {
	if w == 0 || h == 0 {
		if b.width != 0 {
			return nil
		}
		w, h = 1024, 720
	}
	w, h = min(max(w, 320), 1920), min(max(h, 240), 2000)
	if w == b.width && h == b.height {
		return nil
	}
	err := b.call("Emulation.setDeviceMetricsOverride", map[string]any{"width": w, "height": h, "deviceScaleFactor": 1, "mobile": false}, nil)
	if err == nil {
		b.width, b.height = w, h
	}
	return err
}

func (b *Browser) move(back bool) error {
	var h struct {
		Current int `json:"currentIndex"`
		Entries []struct {
			ID  int    `json:"id"`
			URL string `json:"url"`
		} `json:"entries"`
	}
	if err := b.call("Page.getNavigationHistory", nil, &h); err != nil {
		return err
	}
	to := h.Current + 1
	if back {
		to = h.Current - 1
	}
	if to < 0 || to >= len(h.Entries) || h.Entries[to].URL == "about:blank" {
		return nil
	}
	return b.call("Page.navigateToHistoryEntry", map[string]any{"entryId": h.Entries[to].ID}, nil)
}

func (b *Browser) view(read bool) (View, error) {
	v := View{Width: b.width, Height: b.height, URL: b.value("location.href"), Title: b.value("document.title"), Tabs: b.tabs(), Active: b.active}
	if read {
		v.Text = b.value("(document.body ? document.body.innerText : '').slice(0, 20000)")
	}
	var shot struct {
		Data []byte `json:"data"`
	}
	// A page that is changing may refuse once, so a picture is asked for again.
	var err error
	for range 3 {
		if b.s == nil {
			return v, errors.New("the browser stopped. Try again")
		}
		if err = b.call("Page.captureScreenshot", map[string]any{"format": "jpeg", "quality": 70}, &shot); err == nil {
			break
		}
		time.Sleep(200 * time.Millisecond)
	}
	v.Image = shot.Data
	return v, err
}

// Close ends the browser.
func (b *Browser) Close() {
	b.mu.Lock()
	defer b.mu.Unlock()
	b.stop()
}

func (b *Browser) stop() {
	if b.s != nil {
		// Asking first lets the browser end its helper processes and save.
		_ = b.s.conn.SetDeadline(time.Now().Add(2 * time.Second))
		_ = b.s.write(1, []byte(`{"id":0,"method":"Browser.close"}`))
	}
	if cmd := b.cmd; cmd != nil {
		done := make(chan struct{})
		go func() { _ = cmd.Wait(); close(done) }()
		select {
		case <-done:
		case <-time.After(3 * time.Second):
			_ = cmd.Process.Kill()
			<-done
		}
	}
	if b.s != nil {
		_ = b.s.conn.Close()
	}
	b.s, b.cmd, b.width, b.height = nil, nil, 0, 0
	b.port, b.active, b.order = "", "", nil
}
