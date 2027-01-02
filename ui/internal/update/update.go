// Package update notices a new version of Fenvyr and installs it when the user
// says so. It asks GitHub for the name of the newest release and sends nothing
// about the user or their projects. FENVYR_NO_UPDATE=1 switches it off.
package update

import (
	"archive/tar"
	"archive/zip"
	"bytes"
	"compress/gzip"
	"context"
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"fmt"
	"io"
	"io/fs"
	"net/http"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"runtime"
	"strconv"
	"strings"
	"sync"
	"time"

	"github.com/Zubair-hussain/fenvyr/ui/internal/engine"
	"github.com/Zubair-hussain/fenvyr/ui/internal/home"
)

// Releases is where new versions are published.
var Releases = "https://github.com/Zubair-hussain/FENVYR/releases"

// ErrRestart says that a new version is in place and should be started.
var ErrRestart = errors.New("start the new version")

// ErrSource tells the user of a copy that was built from source what to do.
var ErrSource = errors.New("this copy was built from source. Update it with git pull, and build it again")

// State is what an interface needs to know to ask the user.
type State struct {
	Current string `json:"current"`
	Latest  string `json:"latest"`
	Newer   bool   `json:"newer"`
	// Can is false for a copy that was built from source. It is never replaced,
	// and its user is not asked: only git knows whether it is up to date.
	Can   bool   `json:"can"`
	Notes string `json:"notes"`
}

// Updater checks at most once in a while, however often it is asked.
type Updater struct {
	mu      sync.Mutex
	current string
	latest  string
	asked   time.Time
}

const again = 10 * time.Minute

var number = regexp.MustCompile(`\d+\.\d+\.\d+`)

// version asks the engine, because both programs are always installed together.
func version() string {
	path, err := engine.Path()
	if err != nil {
		return ""
	}
	out, err := exec.Command(path, "--version").Output()
	if err != nil {
		return ""
	}
	return number.FindString(string(out))
}

// Newer compares versions by their numbers: 0.1.10 is newer than 0.1.9.
func Newer(a, b string) bool {
	x, y := strings.Split(a, "."), strings.Split(b, ".")
	if len(x) != 3 || len(y) != 3 {
		return false
	}
	for i := range x {
		m, err1 := strconv.Atoi(x[i])
		n, err2 := strconv.Atoi(y[i])
		if err1 != nil || err2 != nil {
			return false
		}
		if m != n {
			return m > n
		}
	}
	return false
}

// Check finds out whether there is a newer version.
func (u *Updater) Check(ctx context.Context) (State, error) {
	u.mu.Lock()
	defer u.mu.Unlock()
	if u.current == "" {
		u.current = version()
	}
	s := State{Current: u.current, Can: installed()}
	if os.Getenv("FENVYR_NO_UPDATE") != "" || u.current == "" {
		return s, nil
	}
	if u.latest == "" || time.Since(u.asked) > again {
		v, err := newest(ctx)
		if err != nil {
			return s, err
		}
		u.latest, u.asked = v, time.Now()
	}
	s.Latest, s.Newer, s.Notes = u.latest, s.Can && Newer(u.latest, u.current), Releases+"/tag/v"+u.latest
	return s, nil
}

// newest reads the version from the address that "latest" leads to.
func newest(ctx context.Context) (string, error) {
	ctx, stop := context.WithTimeout(ctx, 20*time.Second)
	defer stop()
	r, err := http.NewRequestWithContext(ctx, http.MethodHead, Releases+"/latest", nil)
	if err != nil {
		return "", err
	}
	c := http.Client{CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse }}
	res, err := c.Do(r)
	if err != nil {
		return "", err
	}
	res.Body.Close()
	_, tag, _ := strings.Cut(res.Header.Get("Location"), "/tag/v")
	if tag == "" || number.FindString(tag) != tag {
		return "", fmt.Errorf("GitHub did not name the newest version (%d)", res.StatusCode)
	}
	return tag, nil
}

// appDir is where the installer puts the programs. A test uses another place.
var appDir = func() string { return filepath.Join(home.Dir(), "app") }

// self is this program's own folder.
func self() string {
	p, err := os.Executable()
	if err != nil {
		return ""
	}
	if real, err := filepath.EvalSymlinks(p); err == nil {
		p = real
	}
	return filepath.Dir(p)
}

func installed() bool {
	a, err1 := os.Stat(self())
	b, err2 := os.Stat(appDir())
	return err1 == nil && err2 == nil && os.SameFile(a, b)
}

// archive is the name of the download for this computer. See scripts/package.sh.
func archive() string {
	switch runtime.GOOS {
	case "windows":
		return "fenvyr-windows-x64.zip"
	case "darwin":
		return "fenvyr-macos-" + arch() + ".tar.gz"
	}
	return "fenvyr-linux-" + arch() + ".tar.gz"
}

func arch() string {
	if runtime.GOARCH == "amd64" {
		return "x64"
	}
	return runtime.GOARCH
}

// Install puts the newest version in place of this one. What runs keeps
// running: the old files are moved aside and removed at the next start.
func (u *Updater) Install(ctx context.Context) (string, error) {
	s, err := u.Check(ctx)
	if err != nil {
		return "", fmt.Errorf("GitHub cannot be reached: %w", err)
	}
	if !s.Can {
		return "", ErrSource
	}
	if !s.Newer {
		return "", errors.New("this is already the newest version")
	}
	u.mu.Lock()
	defer u.mu.Unlock()
	return s.Latest, install(ctx, Releases+"/download/v"+s.Latest+"/", appDir())
}

func install(ctx context.Context, from, app string) error {
	name := archive()
	sums, err := download(ctx, from+"SHA256SUMS", 1<<20)
	if err != nil {
		return err
	}
	pack, err := download(ctx, from+name, 1<<30)
	if err != nil {
		return err
	}
	if got := sha256.Sum256(pack); hex.EncodeToString(got[:]) != wanted(string(sums), name) {
		return errors.New("the download is damaged: its hash does not match. Nothing was changed")
	}
	// Next to the app, so that moving files is one step on the same disk.
	tmp, err := os.MkdirTemp(filepath.Dir(app), "app.new-")
	if err != nil {
		return err
	}
	defer os.RemoveAll(tmp)
	if strings.HasSuffix(name, ".zip") {
		err = unzip(pack, tmp)
	} else {
		err = untar(pack, tmp)
	}
	if err != nil {
		return fmt.Errorf("the download cannot be opened: %w. Nothing was changed", err)
	}
	exe := ""
	if runtime.GOOS == "windows" {
		exe = ".exe"
	}
	for _, f := range []string{"fenvyr" + exe, "fenvyr-engine" + exe} {
		if st, err := os.Stat(filepath.Join(tmp, f)); err != nil || !st.Mode().IsRegular() {
			return errors.New("the download is not complete. Nothing was changed")
		}
	}
	return swap(app, tmp)
}

func wanted(sums, name string) string {
	for _, l := range strings.Split(sums, "\n") {
		if f := strings.Fields(l); len(f) == 2 && strings.TrimPrefix(f[1], "*") == name {
			return f[0]
		}
	}
	return "none"
}

func download(ctx context.Context, url string, most int64) ([]byte, error) {
	r, err := http.NewRequestWithContext(ctx, http.MethodGet, url, nil)
	if err != nil {
		return nil, err
	}
	res, err := http.DefaultClient.Do(r)
	if err != nil {
		return nil, fmt.Errorf("the download failed: %w", err)
	}
	defer res.Body.Close()
	if res.StatusCode != http.StatusOK {
		return nil, fmt.Errorf("the download failed: %s (%d)", url, res.StatusCode)
	}
	b, err := io.ReadAll(io.LimitReader(res.Body, most+1))
	if err == nil && int64(len(b)) > most {
		err = errors.New("it is too large")
	}
	if err != nil {
		return nil, fmt.Errorf("the download failed: %w", err)
	}
	return b, nil
}

// place writes one file of an archive. A name that leads out of the folder is refused.
func place(dir, name string, mode fs.FileMode, from io.Reader) error {
	name = filepath.FromSlash(strings.ReplaceAll(name, `\`, "/"))
	if !filepath.IsLocal(name) {
		return fmt.Errorf("%q leads out of the folder", name)
	}
	to := filepath.Join(dir, name)
	if err := os.MkdirAll(filepath.Dir(to), 0o755); err != nil {
		return err
	}
	f, err := os.OpenFile(to, os.O_CREATE|os.O_EXCL|os.O_WRONLY, mode&0o755|0o600)
	if err != nil {
		return err
	}
	// The archive was checked against its hash, so its size is what was published.
	_, err = io.Copy(f, from)
	return errors.Join(err, f.Close())
}

func unzip(pack []byte, dir string) error {
	z, err := zip.NewReader(bytes.NewReader(pack), int64(len(pack)))
	if err != nil {
		return err
	}
	for _, f := range z.File {
		if f.FileInfo().IsDir() || strings.HasSuffix(f.Name, `\`) {
			continue
		}
		r, err := f.Open()
		if err != nil {
			return err
		}
		err = place(dir, f.Name, 0o644, r)
		r.Close()
		if err != nil {
			return err
		}
	}
	return nil
}

func untar(pack []byte, dir string) error {
	g, err := gzip.NewReader(bytes.NewReader(pack))
	if err != nil {
		return err
	}
	t := tar.NewReader(g)
	for {
		h, err := t.Next()
		if err == io.EOF {
			return nil
		}
		if err != nil {
			return err
		}
		switch h.Typeflag {
		case tar.TypeDir:
		case tar.TypeReg:
			if err := place(dir, h.Name, h.FileInfo().Mode(), t); err != nil {
				return err
			}
		default:
			return fmt.Errorf("%q is neither a file nor a folder", h.Name)
		}
	}
}

// swap moves the old files aside and the new ones in, one by one: Windows does
// not move a folder while a program in it runs, but it does move the program.
// When one step fails, everything goes back to where it was.
func swap(app, fresh string) error {
	old, err := os.MkdirTemp(filepath.Dir(app), "app.old-")
	if err != nil {
		return err
	}
	var undo []func()
	move := func(from, to string) error {
		err := os.Rename(from, to)
		if err == nil {
			undo = append(undo, func() { _ = os.Rename(to, from) })
		}
		return err
	}
	all := func(from, to string) error {
		list, err := os.ReadDir(from)
		if err != nil {
			return err
		}
		for _, e := range list {
			if err := move(filepath.Join(from, e.Name()), filepath.Join(to, e.Name())); err != nil {
				return err
			}
		}
		return nil
	}
	if err = all(app, old); err == nil {
		err = all(fresh, app)
	}
	if err != nil {
		for i := len(undo) - 1; i >= 0; i-- {
			undo[i]()
		}
		_ = os.Remove(old)
		return fmt.Errorf("the files are in use. Close other Fenvyr windows and try again (%w)", err)
	}
	_ = os.RemoveAll(old) // what still runs stays until Clean
	return nil
}

// Clean removes what an earlier update left behind.
func Clean() {
	left, _ := filepath.Glob(filepath.Join(home.Dir(), "app.old-*"))
	for _, d := range left {
		_ = os.RemoveAll(d)
	}
}

// Start runs the version that is now installed and waits for it, so the
// terminal stays with it. Values in more are added to its environment.
func Start(args []string, more ...string) error {
	exe := "fenvyr"
	if runtime.GOOS == "windows" {
		exe += ".exe"
	}
	cmd := exec.Command(filepath.Join(appDir(), exe), args...)
	cmd.Stdin, cmd.Stdout, cmd.Stderr = os.Stdin, os.Stdout, os.Stderr
	cmd.Env = append(os.Environ(), more...)
	return cmd.Run()
}
