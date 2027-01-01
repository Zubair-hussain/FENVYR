# fake in ui/internal/engine/engine_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func fake(t *testing.T) *Client
```

## Source

```
func fake(t *testing.T) *Client {
	t.Helper()
	cmd := exec.Command(os.Args[0])
	cmd.Env = append(os.Environ(), "FAKE_ENGINE=1")
	c, err := startCommand(cmd)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(c.Close)
	return c
}
```

[ui/internal/engine/engine_test.go, lines 38 to 48](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine_test.go#L38-L48)

## See also

- [ui/internal/engine/engine_test.go](../source/ui-engine-engine-test.md)
