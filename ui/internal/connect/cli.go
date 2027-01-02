package connect

import (
	"bufio"
	"context"
	"errors"
	"fmt"
	"io"
	"os"
	"os/signal"
	"strings"

	"github.com/charmbracelet/x/term"
)

// Command runs "connect", "disconnect" and the commands of the connectors from
// the command line. It reports false for every other command.
func Command(args []string, root string, open func(string)) (bool, error) {
	if len(args) == 0 {
		return false, nil
	}
	s := Find(args[0])
	if s == nil && args[0] != "connect" && args[0] != "disconnect" {
		return false, nil
	}
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt)
	defer stop()
	h := Wrap(nil, root, open)
	if s != nil {
		t := strings.Join(args[1:], " ")
		if t == "-" {
			b, err := io.ReadAll(io.LimitReader(os.Stdin, 8<<20))
			if err != nil {
				return true, err
			}
			t = string(b)
		}
		said := false
		r, err := h.ask(ctx, s, strings.TrimSpace(t), func(event string, data any) {
			switch event {
			case "token":
				said = true
				fmt.Print(data)
			case "progress":
				fmt.Fprintf(os.Stderr, "  %v\n", data)
			}
		})
		if err == nil && !said {
			fmt.Print(r.Answer)
		}
		fmt.Println()
		return true, err
	}
	if len(args) == 1 {
		for _, s := range states() {
			on := "off"
			if s.On {
				on = "on"
			}
			fmt.Printf("%-4s %-8s %s\n", on, s.Name, s.About)
		}
		fmt.Println("\nConnect one with: fenvyr connect NAME\nNothing is sent to a service unless you use its command.")
		return true, nil
	}
	if s = Find(args[1]); s == nil || len(args) > 2 {
		// A key on the command line would stay in the history of the terminal.
		return true, errors.New("use: fenvyr connect NAME. You are asked for the key after that. See the names with: fenvyr connect")
	}
	if args[0] == "disconnect" {
		if err := saveKeys(s, nil); err != nil {
			return true, err
		}
		fmt.Printf("%s is disconnected, and its key was removed from this computer.\n", s.Title)
		if keys(s) != nil {
			fmt.Printf("The variable %s still holds a key, and it is used while it is set.\n", s.env)
		}
		return true, nil
	}
	fmt.Printf("%s\n%s\n\n", s.How, s.Link)
	with, in := map[string]string{}, bufio.NewReader(os.Stdin)
	for _, f := range s.Fields {
		fmt.Printf("%s: ", f.Label)
		if f.Secret && term.IsTerminal(os.Stdin.Fd()) {
			b, err := term.ReadPassword(os.Stdin.Fd())
			fmt.Println("(hidden)")
			if err != nil {
				return true, err
			}
			with[f.Name] = string(b)
			continue
		}
		line, err := in.ReadString('\n')
		if err != nil && line == "" {
			return true, fmt.Errorf("fill in: %s", f.Label)
		}
		with[f.Name] = line
	}
	if err := h.Connect(ctx, s, with, func(t string) { fmt.Fprintf(os.Stderr, "  %s\n", t) }); err != nil {
		return true, err
	}
	fmt.Printf("%s is connected. Use it with: fenvyr %s %s\n", s.Title, s.Name, s.Args)
	return true, nil
}
