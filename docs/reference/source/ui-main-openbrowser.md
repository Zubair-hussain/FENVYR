# openBrowser in ui/main.go

[Documentation](../README.md) · Source reference

openBrowser prefers a window of its own, without tabs and an address bar.

## Signature

```
func openBrowser(url string)
```

## Source

```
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
```

## Called from

- [ui/main.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go)

[ui/main.go, lines 175 to 188](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go#L175-L188)

## See also

- [ui/main.go](../source/ui-main.md)
