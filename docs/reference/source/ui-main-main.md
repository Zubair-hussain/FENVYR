# main in ui/main.go

[Documentation](../README.md) · Source reference

## Signature

```
func main()
```

## Source

```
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
```

[ui/main.go, lines 43 to 52](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go#L43-L52)

## See also

- [ui/main.go](../source/ui-main.md)
