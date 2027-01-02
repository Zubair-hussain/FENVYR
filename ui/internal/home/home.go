// Package home knows where Fenvyr keeps its files on this computer.
package home

import (
	"encoding/json"
	"os"
	"path/filepath"
)

// Dir holds settings, chats and models. FENVYR_HOME overrides ~/.fenvyr.
func Dir() string {
	if d := os.Getenv("FENVYR_HOME"); d != "" {
		return d
	}
	home, _ := os.UserHomeDir()
	return filepath.Join(home, ".fenvyr")
}

// Gallery is where pictures and videos are kept. See engine/src/create.rs.
func Gallery() string {
	if d := os.Getenv("FENVYR_GALLERY"); d != "" {
		return d
	}
	home, _ := os.UserHomeDir()
	return filepath.Join(home, "Fenvyr")
}

// Write replaces a file in one step, so a crash cannot leave half of it. Only
// the user can read it.
func Write(path string, v any) error {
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
