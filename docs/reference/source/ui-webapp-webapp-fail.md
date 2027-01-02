# fail in ui/internal/webapp/webapp.go

[Documentation](../README.md) · Source reference

## Signature

```
func fail(w http.ResponseWriter, err error)
```

## Source

```
func fail(w http.ResponseWriter, err error) { http.Error(w, err.Error(), http.StatusBadRequest) }
```

[ui/internal/webapp/webapp.go, lines 112 to 112](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go#L112-L112)

## See also

- [ui/internal/webapp/webapp.go](../source/ui-webapp-webapp.md)
