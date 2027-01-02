# Is in ui/internal/webapp/webapp.go

[Documentation](../README.md) · Source reference

Is makes errors.Is(err, update.ErrRestart) true.

## Signature

```
func (*Restart) Is(err error) bool
```

## Source

```
func (*Restart) Is(err error) bool { return err == update.ErrRestart }
```

[ui/internal/webapp/webapp.go, lines 397 to 397](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp.go#L397-L397)

## See also

- [ui/internal/webapp/webapp.go](../source/ui-webapp-webapp.md)
