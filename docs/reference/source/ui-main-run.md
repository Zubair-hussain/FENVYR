# run in ui/main.go

[Documentation](../README.md) · Source reference

## Signature

```
func run(args []string) error
```

## Source

```
func run(args []string) error {
	first := ""
	if len(args) > 0 {
		first = args[0]
	}
	if first == "-h" || first == "--help" || first == "help" {
		fmt.Println(usage)
		return nil
	}
	// A word that is not a folder may be the command of a plugin.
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
// … 1 more lines
```

[ui/main.go, lines 48 to 108](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go#L48-L108)

## See also

- [ui/main.go](../source/ui-main.md)
