# TestHelper in ui/internal/update/update_test.go

[Documentation](../README.md) · Source reference

TestHelper is not a test: a copy of this program runs it to stay open.

## Signature

```
func TestHelper(t *testing.T)
```

## Source

```
func TestHelper(t *testing.T) {
	if os.Getenv("FENVYR_TEST_WAIT") == "" {
		t.Skip("only for the next test")
	}
	time.Sleep(20 * time.Second)
}
```

[ui/internal/update/update_test.go, lines 193 to 198](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/update/update_test.go#L193-L198)

## See also

- [ui/internal/update/update_test.go](../source/ui-update-update-test.md)
