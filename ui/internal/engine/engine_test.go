package engine

import (
	"bufio"
	"encoding/json"
	"fmt"
	"os"
	"os/exec"
	"sync"
	"testing"
)

// The test program doubles as a fake engine when this variable is set.
func TestMain(m *testing.M) {
	if os.Getenv("FAKE_ENGINE") == "" {
		os.Exit(m.Run())
	}
	sc := bufio.NewScanner(os.Stdin)
	for sc.Scan() {
		var r struct {
			ID     int
			Method string
			Params map[string]any
		}
		_ = json.Unmarshal(sc.Bytes(), &r)
		switch r.Method {
		case "echo":
			fmt.Printf("{\"id\":%d,\"event\":\"progress\",\"data\":\"working\"}\nnot json\n{\"id\":%d,\"result\":%q}\n", r.ID, r.ID, r.Params["text"])
		case "fail":
			fmt.Printf("{\"id\":%d,\"error\":\"no such file\"}\n", r.ID)
		case "die":
			os.Exit(3)
		}
	}
	os.Exit(0)
}

func fake(t *testing.T) *Client {
	t.Helper()
	cmd := exec.Command(os.Args[0])
	cmd.Env = append(os.Environ(), "FAKE_ENGINE=1")
	c, err := startCommand(cmd)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(c.Close)
	return c
}

func TestCallsEventsAndErrors(t *testing.T) {
	c := fake(t)
	var events []string
	r, err := c.Call("echo", map[string]any{"text": "hi"}, func(e Event) { events = append(events, e.Text()) })
	if err != nil || string(r) != `"hi"` || len(events) != 1 || events[0] != "working" {
		t.Fatalf("got %s %v %v", r, err, events)
	}
	if _, err := c.Call("fail", nil, nil); err == nil || err.Error() != "no such file" {
		t.Fatalf("got %v", err)
	}
}

func TestManyCallsAtOnceGetTheirOwnAnswers(t *testing.T) {
	c := fake(t)
	var wg sync.WaitGroup
	for i := range 50 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			want := fmt.Sprintf("%q", fmt.Sprint(i))
			if r, err := c.Call("echo", map[string]any{"text": fmt.Sprint(i)}, nil); err != nil || string(r) != want {
				t.Errorf("got %s %v, want %s", r, err, want)
			}
		}()
	}
	wg.Wait()
}

func TestACrashedEngineDoesNotHangTheInterface(t *testing.T) {
	c := fake(t)
	if _, err := c.Call("die", nil, nil); err == nil {
		t.Fatal("expected an error")
	}
	if _, err := c.Call("echo", nil, nil); err == nil {
		t.Fatal("expected later calls to fail too")
	}
}
