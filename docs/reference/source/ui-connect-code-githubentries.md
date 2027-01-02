# githubEntries in ui/internal/connect/code.go

[Documentation](../README.md) · Source reference

## Signature

```
func githubEntries(all []githubItem) (out []entry)
```

## Source

```
func githubEntries(all []githubItem) (out []entry) {
	for _, i := range all {
		out = append(out, i.entry())
	}
	return out
}
```

## Called from

- [ui/internal/connect/code.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go)

[ui/internal/connect/code.go, lines 260 to 265](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/code.go#L260-L265)

## See also

- [ui/internal/connect/code.go](../source/ui-connect-code.md)
