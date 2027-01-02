# send in ui/internal/webapp/webapp.go

[Documentation](../README.md) · Source reference

## Signature

```
func send(w http.ResponseWriter, v any)
```

## Source

```
func send(w http.ResponseWriter, v any) {
	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(v)
}
```

[ui/internal/webapp/webapp.go, lines 114 to 117](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go#L114-L117)

## See also

- [ui/internal/webapp/webapp.go](../source/ui-webapp-webapp.md)
