// Fenvyr: fix code, draw pictures and make videos with models on your own computer.
package main

import (
	"context"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"os/signal"
	"path/filepath"
	"regexp"
	"runtime"

	"github.com/Zubair-hussain/fenvyr/ui/internal/engine"
	"github.com/Zubair-hussain/fenvyr/ui/internal/tui"
	"github.com/Zubair-hussain/fenvyr/ui/internal/webapp"
)

const usage = `Fenvyr

  fenvyr [FOLDER]            open the terminal interface
  fenvyr app [FOLDER]        open the app window
  fenvyr COMMAND ...         run one command, for scripts and CI

Code:     errors, fix, undo, explain, ask, search, find, symbol, docs, index
Create:   image, edit, video
Talk:     chat
Plugins:  plugins, plugin, sightaud, review
Skills:   skills, and the name of any skill
Settings: models, cloud, trust, untrust, watchdog
Run "fenvyr COMMAND --help" for their options.`

var direct = map[string]bool{"index": true, "search": true, "find": true, "symbol": true, "errors": true, "fix": true, "undo": true, "explain": true, "ask": true, "sightaud": true, "docs": true, "trust": true, "untrust": true, "models": true, "watchdog": true, "cloud": true, "chat": true, "talk": true, "image": true, "edit": true, "video": true, "plugins": true, "plugin": true, "skills": true, "review": true, "serve": true, "status": true, "--version": true}

var word = regexp.MustCompile(`^[a-z0-9][a-z0-9-]+(:[a-z0-9-]+)?$`)

func main() {
	if err := run(os.Args[1:]); err != nil {
		var exit *exec.ExitError
		if errors.As(err, &exit) {
			os.Exit(exit.ExitCode())
		}
		fmt.Fprintln(os.Stderr, "error:", err)
		os.Exit(2)
	}
}

func run(args []string) error {
	first := ""
	if len(args) > 0 {
		first = args[0]
	}
	if first == "-h" || first == "--help" || first == "help" {
		fmt.Println(usage)
		return nil
	}
	// A word that is not a folder may be the command of a plugin or a skill.
	if word.MatchString(first) && first != "app" {
		if st, err := os.Stat(first); err != nil || !st.IsDir() {
			direct[first] = true
		}
	}
	if direct[first] || first == "--root" || first == "--json" {
		path, err := engine.Path()
		if err != nil {
			return err
		}
		cmd := exec.Command(path, args...)
		cmd.Stdin, cmd.Stdout, cmd.Stderr = os.Stdin, os.Stdout, os.Stderr
		return cmd.Run()
	}
	app := first == "app"
	if app {
		args = args[1:]
	}
	if len(args) > 1 {
		return fmt.Errorf("unknown command %q. Run fenvyr --help", args[0])
	}
	root := "."
	if len(args) == 1 {
		root = args[0]
	}
	root, err := filepath.Abs(root)
	if err != nil {
		return err
	}
	if st, err := os.Stat(root); err != nil || !st.IsDir() {
		return fmt.Errorf("%s is not a folder or a command. Run fenvyr --help", root)
	}
	c, err := engine.Start(root)
	if err != nil {
		return err
	}
	if !app {
		defer c.Close()
		return tui.Run(c, root)
	}
	window := webapp.New(c, root, func(root string) (webapp.Engine, error) { return engine.Start(root) })
	defer window.Close()
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt)
	defer stop()
	return webapp.Serve(ctx, window, os.Getenv("FENVYR_PORT"), func(url string) {
		fmt.Printf("Fenvyr is open at\n\n  %s\n\nKeep this window open. Press Ctrl+C to stop.\n", url)
		if os.Getenv("FENVYR_NO_BROWSER") == "" {
			openBrowser(url)
		}
	})
}

// openBrowser prefers a window of its own, without tabs and an address bar.
func openBrowser(url string) {
	for _, p := range []string{
		filepath.Join(os.Getenv("ProgramFiles(x86)"), "Microsoft", "Edge", "Application", "msedge.exe"),
		filepath.Join(os.Getenv("ProgramFiles"), "Google", "Chrome", "Application", "chrome.exe"),
		"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/usr/bin/google-chrome", "/usr/bin/chromium",
	} {
		if st, err := os.Stat(p); err == nil && !st.IsDir() && filepath.IsAbs(p) {
			if exec.Command(p, "--app="+url, "--window-size=1360,860").Start() == nil {
				return
			}
		}
	}
	name, args := "xdg-open", []string{url}
	switch runtime.GOOS {
	case "windows":
		name, args = "rundll32", []string{"url.dll,FileProtocolHandler", url}
	case "darwin":
		name = "open"
	}
	_ = exec.Command(name, args...).Start()
}
