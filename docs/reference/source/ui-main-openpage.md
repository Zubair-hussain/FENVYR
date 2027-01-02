# openPage in ui/main.go

[Documentation](../README.md) · Source reference

openPage shows a page in the browser the user normally uses.

## Signature

```
func openPage(url string)
```

## Source

```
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
```

## Called from

- [ui/main.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go)

[ui/main.go, lines 191 to 200](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/main.go#L191-L200)

## See also

- [ui/main.go](../source/ui-main.md)
