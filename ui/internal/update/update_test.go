package update

import (
	"archive/tar"
	"archive/zip"
	"bytes"
	"compress/gzip"
	"context"
	"crypto/sha256"
	"encoding/hex"
	"net/http"
	"net/http/httptest"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strings"
	"testing"
	"time"
)

func TestVersionsAreComparedByNumber(t *testing.T) {
	for _, c := range []struct {
		a, b string
		want bool
	}{{"0.1.10", "0.1.9", true}, {"0.1.9", "0.1.10", false}, {"1.0.0", "0.9.9", true}, {"0.1.2", "0.1.2", false}, {"", "0.1.2", false}, {"0.1", "0.0.1", false}, {"x.y.z", "0.0.1", false}} {
		if Newer(c.a, c.b) != c.want {
			t.Errorf("%+v", c)
		}
	}
}

func exe(name string) string {
	if runtime.GOOS == "windows" {
		return name + ".exe"
	}
	return name
}

// pack makes an archive in the form of this system.
func pack(t *testing.T, files map[string]string) []byte {
	t.Helper()
	var b bytes.Buffer
	if runtime.GOOS == "windows" {
		z := zip.NewWriter(&b)
		for n, s := range files {
			w, err := z.Create(n)
			if err != nil {
				t.Fatal(err)
			}
			_, _ = w.Write([]byte(s))
		}
		_ = z.Close()
		return b.Bytes()
	}
	return tarball(files, tar.TypeReg)
}

func tarball(files map[string]string, kind byte) []byte {
	var b bytes.Buffer
	g := gzip.NewWriter(&b)
	w := tar.NewWriter(g)
	for n, s := range files {
		h := &tar.Header{Name: n, Mode: 0o755, Typeflag: kind}
		if kind == tar.TypeReg {
			h.Size = int64(len(s))
		} else {
			h.Linkname = s
		}
		_ = w.WriteHeader(h)
		if kind == tar.TypeReg {
			_, _ = w.Write([]byte(s))
		}
	}
	_ = w.Close()
	_ = g.Close()
	return b.Bytes()
}

// releases plays GitHub with version 9.0.0.
func releases(t *testing.T, data []byte, sum string) {
	t.Helper()
	if sum == "" {
		s := sha256.Sum256(data)
		sum = hex.EncodeToString(s[:])
	}
	mux := http.NewServeMux()
	mux.HandleFunc("/latest", func(w http.ResponseWriter, r *http.Request) { http.Redirect(w, r, "/tag/v9.0.0", http.StatusFound) })
	mux.HandleFunc("/download/v9.0.0/SHA256SUMS", func(w http.ResponseWriter, _ *http.Request) {
		_, _ = w.Write([]byte("00  other.zip\n" + sum + "  " + archive() + "\n"))
	})
	mux.HandleFunc("/download/v9.0.0/"+archive(), func(w http.ResponseWriter, _ *http.Request) { _, _ = w.Write(data) })
	srv := httptest.NewServer(mux)
	old := Releases
	Releases = srv.URL
	t.Cleanup(func() { srv.Close(); Releases = old })
}

// folder is an installed version 1, with a program in it that can run.
func folder(t *testing.T) string {
	t.Helper()
	home := t.TempDir()
	t.Setenv("FENVYR_HOME", home)
	app := filepath.Join(home, "app")
	_ = os.MkdirAll(filepath.Join(app, "plugins"), 0o755)
	for n, s := range map[string]string{exe("fenvyr"): "old", exe("fenvyr-engine"): "old", "plugins/gone.json": "old"} {
		if err := os.WriteFile(filepath.Join(app, filepath.FromSlash(n)), []byte(s), 0o755); err != nil {
			t.Fatal(err)
		}
	}
	return app
}

func read(app, name string) string {
	b, _ := os.ReadFile(filepath.Join(app, filepath.FromSlash(name)))
	return string(b)
}

func whole() map[string]string {
	return map[string]string{exe("fenvyr"): "new", exe("fenvyr-engine"): "new", "plugins/seo.json": "new"}
}

func TestANewVersionReplacesTheOldOne(t *testing.T) {
	app := folder(t)
	releases(t, pack(t, whole()), "")
	if err := install(context.Background(), Releases+"/download/v9.0.0/", app); err != nil {
		t.Fatal(err)
	}
	for n := range whole() {
		if read(app, n) != "new" {
			t.Errorf("%s was not replaced", n)
		}
	}
	if read(app, "plugins/gone.json") != "" {
		t.Error("an old file is still there")
	}
	if left, _ := filepath.Glob(filepath.Join(filepath.Dir(app), "app.*")); len(left) != 0 {
		t.Error("left behind:", left)
	}
}

func TestABadDownloadChangesNothing(t *testing.T) {
	missing, outside := whole(), whole()
	delete(missing, exe("fenvyr-engine"))
	outside["../../evil"] = "evil"
	for name, c := range map[string]struct {
		data []byte
		sum  string
	}{
		"wrong hash": {pack(t, whole()), strings.Repeat("0", 64)}, "not an archive": {[]byte("hello"), ""},
		"not complete": {pack(t, missing), ""}, "leads outside": {pack(t, outside), ""},
	} {
		t.Run(name, func(t *testing.T) {
			app := folder(t)
			releases(t, c.data, c.sum)
			if install(context.Background(), Releases+"/download/v9.0.0/", app) == nil {
				t.Error("it was installed")
			}
			if read(app, exe("fenvyr")) != "old" || read(app, "plugins/gone.json") != "old" {
				t.Error("the old version was changed")
			}
			if left, _ := filepath.Glob(filepath.Join(filepath.Dir(app), "app.*")); len(left) != 0 {
				t.Error("left behind:", left)
			}
			if _, err := os.Stat(filepath.Join(filepath.Dir(filepath.Dir(app)), "evil")); err == nil {
				t.Error("a file was written outside")
			}
		})
	}
}

func TestLinksInAnArchiveAreRefused(t *testing.T) {
	if untar(tarball(map[string]string{"fenvyr": "/etc/passwd"}, tar.TypeSymlink), t.TempDir()) == nil {
		t.Error("a link was unpacked")
	}
	dir := t.TempDir()
	if err := untar(tarball(whole(), tar.TypeReg), dir); err != nil || read(dir, "plugins/seo.json") != "new" {
		t.Error(err)
	}
}

func TestAFailedSwapPutsEverythingBack(t *testing.T) {
	app := folder(t)
	if swap(app, filepath.Join(t.TempDir(), "missing")) == nil {
		t.Fatal("it should fail")
	}
	if read(app, exe("fenvyr")) != "old" || read(app, "plugins/gone.json") != "old" {
		t.Error("the old version did not come back")
	}
}

// TestHelper is not a test: a copy of this program runs it to stay open.
func TestHelper(t *testing.T) {
	if os.Getenv("FENVYR_TEST_WAIT") == "" {
		t.Skip("only for the next test")
	}
	time.Sleep(20 * time.Second)
}

func TestAProgramThatRunsCanBeReplaced(t *testing.T) {
	app := folder(t)
	me, err := os.ReadFile(os.Args[0])
	if err != nil {
		t.Fatal(err)
	}
	running := filepath.Join(app, exe("fenvyr"))
	if err := os.WriteFile(running, me, 0o755); err != nil {
		t.Fatal(err)
	}
	cmd := exec.Command(running, "-test.run=^TestHelper$")
	cmd.Env = append(os.Environ(), "FENVYR_TEST_WAIT=1")
	if err := cmd.Start(); err != nil {
		t.Fatal(err)
	}
	releases(t, pack(t, whole()), "")
	err = install(context.Background(), Releases+"/download/v9.0.0/", app)
	got := read(app, exe("fenvyr"))
	_ = cmd.Process.Kill()
	_ = cmd.Wait()
	if err != nil || got != "new" {
		t.Fatal(got, err)
	}
	Clean()
	if left, _ := filepath.Glob(filepath.Join(filepath.Dir(app), "app.old-*")); len(left) != 0 {
		t.Error("the old version is still there:", left)
	}
}

func TestTheUserIsToldOnlyAboutNewerVersions(t *testing.T) {
	folder(t)
	releases(t, nil, "")
	// This test does not run from the app folder, like a copy built from source.
	source := Updater{current: "0.1.2"}
	if s, err := source.Check(context.Background()); err != nil || s.Newer || s.Can || s.Latest != "9.0.0" {
		t.Errorf("%+v %v", s, err)
	}
	if _, err := source.Install(context.Background()); err != ErrSource {
		t.Error("a copy built from source was replaced", err)
	}
	old := appDir
	appDir = self
	defer func() { appDir = old }()
	for current, want := range map[string]bool{"0.1.2": true, "9.0.0": false, "10.0.0": false} {
		u := Updater{current: current}
		s, err := u.Check(context.Background())
		if err != nil || s.Newer != want || s.Latest != "9.0.0" || !s.Can {
			t.Errorf("%s: %+v %v", current, s, err)
		}
	}
	t.Setenv("FENVYR_NO_UPDATE", "1")
	Releases = "http://127.0.0.1:1"
	u := Updater{current: "0.1.2"}
	if s, err := u.Check(context.Background()); err != nil || s.Newer {
		t.Error("it looked although it is switched off", s, err)
	}
	t.Setenv("FENVYR_NO_UPDATE", "")
	if s, err := u.Check(context.Background()); err == nil || s.Newer {
		t.Error("no internet must not look like a new version", s)
	}
}
