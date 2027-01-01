# Path in ui/internal/engine/engine.go

[Documentation](../README.md) · Source reference

Path finds the engine program: FENVYR_ENGINE, then next to this program, then the build folder of a source checkout. The current folder is never searched, because it is usually someone&#x27;s project.

## Signature

```
func Path() (string, error)
```

## Source

```
func Path() (string, error) {
	name := "fenvyr-engine"
	if runtime.GOOS == "windows" {
		name += ".exe"
	}
	if p := os.Getenv("FENVYR_ENGINE"); p != "" {
		return p, nil
	}
	self, err := os.Executable()
	if err != nil {
		return "", err
	}
	if real, err := filepath.EvalSymlinks(self); err == nil {
		self = real
	}
	dir := filepath.Dir(self)
	for _, p := range []string{filepath.Join(dir, name), filepath.Join(dir, "..", "engine", "target", "release", name)} {
		if st, err := os.Stat(p); err == nil && !st.IsDir() {
			return p, nil
		}
	}
	return "", fmt.Errorf("%s was not found next to %s", name, self)
}
```

[ui/internal/engine/engine.go, lines 62 to 84](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine.go#L62-L84)

## See also

- [ui/internal/engine/engine.go](../source/ui-engine-engine.md)
