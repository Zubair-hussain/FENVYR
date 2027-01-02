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

- [ui/internal/connect/models.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/models.go)
- [ui/internal/webapp/webapp.go](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go)

[ui/internal/webapp/store.go, lines 68 to 72](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/store.go#L68-L72)

## See also

- [ui/internal/webapp/store.go](../source/ui-webapp-store.md)
