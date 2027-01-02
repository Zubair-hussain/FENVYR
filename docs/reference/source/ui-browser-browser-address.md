# Address in ui/internal/browser/browser.go

[Documentation](../README.md) · Source reference

Address turns what was typed into an address. Only web pages can be opened, so the page cannot be used to read files on this computer.

## Signature

```
func Address(typed string) (string, error)
```

## Source

```
func Address(typed string) (string, error) {
	t := strings.TrimSpace(typed)
	if t == "" {
		return "", errors.New("write an address, or words to search for")
	}
	low := strings.ToLower(t)
	if !strings.Contains(low, "://") {
		host, _, _ := strings.Cut(low, "/")
		name, port, hasPort := strings.Cut(host, ":")
		_, notPort := strconv.Atoi(port)
		switch {
		case strings.ContainsAny(t, " \t") || hasPort && notPort != nil && port != "":
			if hasPort && !strings.ContainsAny(t, " \t") {
				return "", errors.New("only web pages can be opened")
			}
			return "https://duckduckgo.com/?q=" + url.QueryEscape(t), nil
		case name == "localhost" || name == "127.0.0.1":
			t = "http://" + t
		case strings.Contains(name, "."):
			t = "https://" + t
		default:
			return "https://duckduckgo.com/?q=" + url.QueryEscape(t), nil
		}
	}
	u, err := url.Parse(t)
	if err != nil || (u.Scheme != "http" && u.Scheme != "https") || u.Host == "" {
		return "", errors.New("only web pages can be opened")
	}
	return u.String(), nil
}
```

## Called from

- [ui/internal/browser/browser.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go)
- [ui/internal/browser/browser_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser_test.go)

[ui/internal/browser/browser.go, lines 90 to 119](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/browser/browser.go#L90-L119)

## See also

- [ui/internal/browser/browser.go](../source/ui-browser-browser.md)
