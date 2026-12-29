// Package engine starts the Rust engine and talks to it in JSON lines.
package engine

import (
	"bufio"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"sync"
)

// Event is something the engine reports while a call is still running.
type Event struct {
	Name string
	Data json.RawMessage
}

// Text returns the event's data when it is a plain string.
func (e Event) Text() string {
	var s string
	_ = json.Unmarshal(e.Data, &s)
	return s
}

// Client is one running engine. Calls are answered one at a time, in order.
type Client struct {
	cmd     *exec.Cmd
	in      io.WriteCloser
	writeMu sync.Mutex
	mu      sync.Mutex
	next    int
	waiting map[int]*call
	dead    error
}

type call struct {
	onEvent func(Event)
	done    chan reply
}

type reply struct {
	result json.RawMessage
	err    error
}

type message struct {
	ID     *int            `json:"id"`
	Event  string          `json:"event"`
	Data   json.RawMessage `json:"data"`
	Result json.RawMessage `json:"result"`
	Error  string          `json:"error"`
}

// Path finds the engine program: FENVYR_ENGINE, then next to this program,
// then the build folder of a source checkout. The current folder is never
// searched, because it is usually someone's project.
func Path() (string, error) {
	name := "fenvyr-engine"
	if runtime.GOOS == "windows" {
		name += ".exe"
	}
	if p := os.Getenv("FENVYR_ENGINE"); p != "" {
		return p, nil
	}
	self, err := os.Executable()
	if err != nil {
		return "", err
	}
	if real, err := filepath.EvalSymlinks(self); err == nil {
		self = real
	}
	dir := filepath.Dir(self)
	for _, p := range []string{filepath.Join(dir, name), filepath.Join(dir, "..", "engine", "target", "release", name)} {
		if st, err := os.Stat(p); err == nil && !st.IsDir() {
			return p, nil
		}
	}
	return "", fmt.Errorf("%s was not found next to %s", name, self)
}

// Start runs the engine for one project folder.
func Start(root string) (*Client, error) {
	path, err := Path()
	if err != nil {
		return nil, err
	}
	return startCommand(exec.Command(path, "--root", root, "serve"))
}

func startCommand(cmd *exec.Cmd) (*Client, error) {
	hideWindow(cmd)
	in, err := cmd.StdinPipe()
	if err != nil {
		return nil, err
	}
	out, err := cmd.StdoutPipe()
	if err != nil {
		return nil, err
	}
	if err := cmd.Start(); err != nil {
		return nil, fmt.Errorf("cannot start the engine: %w", err)
	}
	c := &Client{cmd: cmd, in: in, waiting: map[int]*call{}}
	go c.read(out)
	return c, nil
}

func (c *Client) read(r io.Reader) {
	br := bufio.NewReaderSize(r, 1<<20)
	for {
		line, err := br.ReadBytes('\n')
		if len(line) > 0 {
			c.handle(line)
		}
		if err != nil {
			break
		}
	}
	_ = c.cmd.Wait()
	c.mu.Lock()
	defer c.mu.Unlock()
	c.dead = errors.New("the engine has stopped. Restart Fenvyr")
	for id, w := range c.waiting {
		w.done <- reply{err: c.dead}
		delete(c.waiting, id)
	}
}

func (c *Client) handle(line []byte) {
	var m message
	if json.Unmarshal(line, &m) != nil || m.ID == nil {
		return
	}
	c.mu.Lock()
	w := c.waiting[*m.ID]
	if w != nil && m.Event == "" {
		delete(c.waiting, *m.ID)
	}
	c.mu.Unlock()
	switch {
	case w == nil:
	case m.Event != "":
		if w.onEvent != nil {
			w.onEvent(Event{m.Event, m.Data})
		}
	case m.Error != "":
		w.done <- reply{err: errors.New(m.Error)}
	default:
		w.done <- reply{result: m.Result}
	}
}

// Call runs one engine method and waits for its result.
func (c *Client) Call(method string, params map[string]any, onEvent func(Event)) (json.RawMessage, error) {
	c.mu.Lock()
	if c.dead != nil {
		c.mu.Unlock()
		return nil, c.dead
	}
	c.next++
	id := c.next
	w := &call{onEvent: onEvent, done: make(chan reply, 1)}
	c.waiting[id] = w
	c.mu.Unlock()
	if params == nil {
		params = map[string]any{}
	}
	if err := c.send(map[string]any{"id": id, "method": method, "params": params}); err != nil {
		c.mu.Lock()
		delete(c.waiting, id)
		c.mu.Unlock()
		return nil, fmt.Errorf("the engine is not answering: %w", err)
	}
	r := <-w.done
	return r.result, r.err
}

// Cancel stops the running call.
func (c *Client) Cancel() { _ = c.send(map[string]any{"id": 0, "method": "cancel"}) }

// Close ends the engine and, with it, the model server.
func (c *Client) Close() {
	_ = c.in.Close()
}

func (c *Client) send(v any) error {
	b, err := json.Marshal(v)
	if err != nil {
		return err
	}
	c.writeMu.Lock()
	defer c.writeMu.Unlock()
	_, err = c.in.Write(append(b, '\n'))
	return err
}
