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
// … 32 more lines
```

[ui/main.go, lines 54 to 145](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go#L54-L145)

## See also

- [ui/main.go](../source/ui-main.md)
