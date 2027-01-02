# entry in ui/internal/connect/code.go

[Documentation](../README.md) · Source reference

## Signature

```
func (i githubItem) entry() entry
```

## Source

```
func (i githubItem) entry() entry {
	e := entry{title: i.Title, link: i.Link, state: i.State, author: i.User.Login, made: i.Made, changed: i.Changed, body: i.Body, merge: i.Pull != nil}
	if m := githubLink.FindStringSubmatch(i.Link); m != nil {
		e.place = m[1] + "#" + strconv.Itoa(i.Number)
	}
	if e.author == "" {
		e.author = "a deleted account"
	}
	if i.Pull != nil && i.Pull.Merged != "" {
		e.state = "merged"
	} else if i.Draft {
		e.state += " draft"
	}
	for _, l := range i.Labels {
		e.labels = append(e.labels, l.Name)
	}
	return e
}
```

## Called from

- [engine/src/audit.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs)
- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
- [ui/internal/connect/code.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go)

[ui/internal/connect/code.go, lines 145 to 162](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go#L145-L162)

## See also

- [ui/internal/connect/code.go](../source/ui-connect-code.md)
