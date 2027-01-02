# Command in ui/internal/connect/cli.go

[Documentation](../README.md) · Source reference

Command runs &quot;connect&quot;, &quot;disconnect&quot; and the commands of the connectors from the command line. It reports false for every other command.

## Signature

```
func Command(args []string, root string, open func(string)) (bool, error)
```

## Source

```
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
// … 26 more lines
```

## Called from

- [ui/internal/browser/browser.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go)
- [ui/internal/engine/engine.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine.go)
- [ui/internal/engine/engine_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine_test.go)
- [ui/internal/update/update.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update.go)
- [ui/internal/update/update_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go)
- [ui/main.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go)

[ui/internal/connect/cli.go, lines 18 to 103](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/cli.go#L18-L103)

## See also

- [ui/internal/connect/cli.go](../source/ui-connect-cli.md)
