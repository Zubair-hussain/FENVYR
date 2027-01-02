# TestLongErrorsAndLostConnectionsAreReadable in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestLongErrorsAndLostConnectionsAreReadable(t *testing.T)
```

## Source

```
func TestLongErrorsAndLostConnectionsAreReadable(t *testing.T) {
	if got := refused("Canva", 500, strings.Repeat("é", 400)).Error(); len(got) > 520 || !strings.HasSuffix(got, "...") {
		t.Error(got)
	}
	err := unreachable("Canva", &url.Error{Op: "Get", URL: "https://x/?secret=1", Err: errors.New("no route")})
	if strings.Contains(err.Error(), "secret") || !strings.Contains(err.Error(), "no route") {
		t.Error(err)
	}
}
```

[ui/internal/connect/connect_test.go, lines 439 to 447](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go#L439-L447)

## See also

- [ui/internal/connect/connect_test.go](../source/ui-connect-connect-test.md)
