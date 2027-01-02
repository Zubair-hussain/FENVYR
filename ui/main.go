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
	"strconv"

	"github.com/Zubair-hussain/fenvyr/ui/internal/connect"
	"github.com/Zubair-hussain/fenvyr/ui/internal/engine"
	"github.com/Zubair-hussain/fenvyr/ui/internal/tui"
	"github.com/Zubair-hussain/fenvyr/ui/internal/update"
	"github.com/Zubair-hussain/fenvyr/ui/internal/webapp"
)

const usage = `Fenvyr

  fenvyr [FOLDER]            open the terminal interface
  fenvyr app [FOLDER]        open the app window
  fenvyr COMMAND ...         run one command, for scripts and CI

Code:     errors, fix, undo, explain, ask, search, find, symbol, docs, index
Create:   image, edit, video
Talk:     chat
Plugins:  plugins, plugin, sightaud, review, tests, architect, diagram, seo, access,
          humanize, post, picture, storyboard, youtube
Skills:   skills, and the name of any skill
Online:   connect, disconnect, claude, openai, figma, canva, github, gitlab, notion, slack
Settings: models, cloud, trust, untrust, watchdog, update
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
	if first == "update" {
		return updateNow()
	}
	if done, err := connect.Command(args, ".", openPage); done {
		return err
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
	update.Clean()
	start := func(root string) (*connect.Hub, error) {
		c, err := engine.Start(root)
		if err != nil {
			return nil, err
		}
		return connect.Wrap(c, root, openPage), nil
	}
	c, err := start(root)
	if err != nil {
		return err
	}
	if !app {
		err := tui.Run(c, root, &update.Updater{})
		c.Close()
		if errors.Is(err, update.ErrRestart) {
			return update.Start([]string{root})
		}
		return err
	}
	// Only the version before this one sets the key. The programs that are
	// started from here must not see it.
	key := os.Getenv("FENVYR_KEY")
	_ = os.Unsetenv("FENVYR_KEY")
	window := webapp.New(c, root, func(root string) (webapp.Engine, error) { return start(root) })
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt)
	defer stop()
	err = webapp.Serve(ctx, window, os.Getenv("FENVYR_PORT"), key, func(url string) {
		if key != "" {
			fmt.Println("Fenvyr was updated, and goes on in the same window.")
			return
		}
		fmt.Printf("Fenvyr is open at\n\n  %s\n\nKeep this window open. Press Ctrl+C to stop.\n", url)
		if os.Getenv("FENVYR_NO_BROWSER") == "" {
			openBrowser(url)
		}
	})
	window.Close()
	var again *webapp.Restart
	if errors.As(err, &again) {
		return update.Start([]string{"app", window.Root()}, "FENVYR_PORT="+strconv.Itoa(again.Port), "FENVYR_KEY="+again.Key)
	}
	return err
}

// updateNow is "fenvyr update".
func updateNow() error {
	var u update.Updater
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt)
	defer stop()
	s, err := u.Check(ctx)
	switch {
	case err != nil:
		return fmt.Errorf("cannot look for a new version: %w", err)
	case s.Latest == "":
		fmt.Println("Looking for new versions is switched off, because FENVYR_NO_UPDATE is set.")
		return nil
	case !s.Can:
		fmt.Printf("You have Fenvyr %s, and the newest release is %s.\n", s.Current, s.Latest)
		return update.ErrSource
	case !s.Newer:
		fmt.Printf("Fenvyr %s is the newest version.\n", s.Current)
		return nil
	}
	fmt.Printf("Updating Fenvyr %s to %s\n", s.Current, s.Latest)
	if _, err := u.Install(ctx); err != nil {
		return err
	}
	fmt.Printf("Done. What changed: %s\n", s.Notes)
	return nil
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
	openPage(url)
}

// openPage shows a page in the browser the user normally uses.
func openPage(url string) {
	name, args := "xdg-open", []string{url}
	switch runtime.GOOS {
	case "windows":
		name, args = "rundll32", []string{"url.dll,FileProtocolHandler", url}
	case "darwin":
		name = "open"
	}
	_ = exec.Command(name, args...).Start()
}
