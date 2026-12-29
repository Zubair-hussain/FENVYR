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

func chats() []chatInfo {
	out := []chatInfo{}
	files, _ := filepath.Glob(filepath.Join(dataDir(), "chats", "*.json"))
	for _, f := range files {
		var c chatInfo
		if b, err := os.ReadFile(f); err == nil && json.Unmarshal(b, &c) == nil && c.ID+".json" == filepath.Base(f) {
			out = append(out, c)
		}
	}
	slices.SortFunc(out, func(a, b chatInfo) int { return b.Updated.Compare(a.Updated) })
	return out[:min(len(out), 200)]
}

func projects() []string {
	var all []string
	if b, err := os.ReadFile(filepath.Join(dataDir(), "projects.json")); err == nil {
		_ = json.Unmarshal(b, &all)
	}
	return slices.DeleteFunc(all, func(p string) bool { st, err := os.Stat(p); return err != nil || !st.IsDir() })
}

// remember puts a project at the top of the list.
func remember(root string) {
	all := slices.DeleteFunc(projects(), func(p string) bool { return strings.EqualFold(p, root) })
	all = append([]string{root}, all...)
	_ = write(filepath.Join(dataDir(), "projects.json"), all[:min(len(all), 12)])
}

type made struct {
	Name string    `json:"name"`
	At   time.Time `json:"at"`
}

func creations() []made {
	out := []made{}
	files, _ := os.ReadDir(gallery())
	for _, f := range files {
		if st, err := f.Info(); err == nil && st.Mode().IsRegular() && kinds[strings.ToLower(filepath.Ext(f.Name()))] != "" && !strings.Contains(f.Name(), ".part.") {
			out = append(out, made{f.Name(), st.ModTime()})
		}
	}
	slices.SortFunc(out, func(a, b made) int { return b.At.Compare(a.At) })
	return out[:min(len(out), 60)]
}

var kinds = map[string]string{".png": "image/png", ".jpg": "image/jpeg", ".jpeg": "image/jpeg", ".mp4": "video/mp4"}
