# remember in ui/internal/webapp/store.go

[Documentation](../README.md) · Source reference

remember puts a project at the top of the list.

## Signature

```
func remember(root string)
```

## Source

```
func remember(root string) {
	all := slices.DeleteFunc(projects(), func(p string) bool { return strings.EqualFold(p, root) })
	all = append([]string{root}, all...)
	_ = write(filepath.Join(dataDir(), "projects.json"), all[:min(len(all), 12)])
}
```

## Called from

- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)

[ui/internal/webapp/store.go, lines 92 to 96](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/store.go#L92-L96)

## See also

- [ui/internal/webapp/store.go](../source/ui-webapp-store.md)
