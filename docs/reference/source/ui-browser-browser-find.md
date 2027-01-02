# Find in ui/internal/browser/browser.go

[Documentation](../README.md) · Source reference

Find returns a browser that is installed, or &quot;&quot;.

## Signature

```
func Find() string
```

## Source

```
func Find() string {
	var at []string
	switch runtime.GOOS {
	case "windows":
		for _, root := range []string{os.Getenv("ProgramFiles(x86)"), os.Getenv("ProgramFiles"), os.Getenv("LOCALAPPDATA")} {
			if root != "" {
				at = append(at, filepath.Join(root, "Microsoft", "Edge", "Application", "msedge.exe"), filepath.Join(root, "Google", "Chrome", "Application", "chrome.exe"))
			}
		}
	case "darwin":
		at = []string{"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge", "/Applications/Chromium.app/Contents/MacOS/Chromium"}
	default:
		for _, name := range []string{"google-chrome", "chromium", "chromium-browser", "microsoft-edge"} {
			if p, err := exec.LookPath(name); err == nil && filepath.IsAbs(p) {
				at = append(at, p)
			}
		}
	}
	for _, p := range at {
		if st, err := os.Stat(p); err == nil && !st.IsDir() {
			return p
		}
	}
	return ""
}
```

[ui/internal/browser/browser.go, lines 62 to 86](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go#L62-L86)

## See also

- [ui/internal/browser/browser.go](../source/ui-browser-browser.md)
