package webapp

import (
	"encoding/json"
	"errors"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"time"
)

// Chats and the list of projects are plain JSON files in ~/.fenvyr, on this
// computer only. Deleting a file deletes the chat.

type chatInfo struct {
	ID      string    `json:"id"`
	Title   string    `json:"title"`
	Project string    `json:"project"`
	Updated time.Time `json:"updated"`
}

type chat struct {
	chatInfo
	Items json.RawMessage `json:"items"`
}

func dataDir() string {
	if d := os.Getenv("FENVYR_HOME"); d != "" {
		return d
	}
	home, _ := os.UserHomeDir()
	return filepath.Join(home, ".fenvyr")
}

// gallery is where the engine keeps what it makes. See engine/src/create.rs.
func gallery() string {
	if d := os.Getenv("FENVYR_GALLERY"); d != "" {
		return d
	}
	home, _ := os.UserHomeDir()
	return filepath.Join(home, "Fenvyr")
}

var chatID = regexp.MustCompile(`^[a-z0-9]{8,40}$`)

func chatPath(id string) (string, error) {
	if !chatID.MatchString(id) {
		return "", errors.New("unknown chat")
	}
	return filepath.Join(dataDir(), "chats", id+".json"), nil
}

// write replaces a file in one step, so a crash cannot leave half of it.
func write(path string, v any) error {
	b, err := json.Marshal(v)
	if err != nil {
		return err
	}
	if err := os.MkdirAll(filepath.Dir(path), 0o700); err != nil {
		return err
	}
	if err := os.WriteFile(path+".new", b, 0o600); err != nil {
		return err
	}
	return os.Rename(path+".new", path)
}

