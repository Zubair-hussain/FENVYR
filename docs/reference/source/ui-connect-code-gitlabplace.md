# gitlabPlace in ui/internal/connect/code.go

[Documentation](../README.md) · Source reference

gitlabPlace finds the project, and the kind and number of what is in it.

## Signature

```
func gitlabPlace(text string) (project, kind, number string, ok bool)
```

## Source

```
func gitlabPlace(text string) (project, kind, number string, ok bool) {
	m := gitlabLink.FindStringSubmatch(text)
	if m == nil {
		m = gitlabShort.FindStringSubmatch(text)
	}
	if m == nil {
		return "", "", "", false
	}
	kind = "issues"
	if m[2] == "!" || m[2] == "merge_requests" {
		kind = "merge_requests"
	}
	return m[1], kind, m[3], true
}
```

## Called from

- [ui/internal/connect/code.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go)
- [ui/internal/connect/places_test.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/places_test.go)

[ui/internal/connect/code.go, lines 295 to 308](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go#L295-L308)

## See also

- [ui/internal/connect/code.go](../source/ui-connect-code.md)
