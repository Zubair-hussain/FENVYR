# entry in ui/internal/connect/code.go

[Documentation](../README.md) · Source reference

## Signature

```
func (i gitlabItem) entry() entry
```

## Source

```
func (i gitlabItem) entry() entry {
	e := entry{place: i.References.Full, title: i.Title, link: i.Link, state: i.State, author: i.Author.Username, made: i.Made, changed: i.Changed, body: i.Description, labels: i.Labels}
	if i.Draft {
		e.state += " draft"
	}
	return e
}
```

## Called from

- [engine/src/audit.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/audit.rs)
- [engine/src/fix.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/fix.rs)
- [engine/src/index.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/index.rs)
- [ui/internal/connect/code.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go)

[ui/internal/connect/code.go, lines 281 to 287](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go#L281-L287)

## See also

- [ui/internal/connect/code.go](../source/ui-connect-code.md)
