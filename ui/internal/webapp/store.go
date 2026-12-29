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

