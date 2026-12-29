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

