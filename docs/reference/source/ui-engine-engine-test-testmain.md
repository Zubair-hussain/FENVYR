# TestMain in ui/internal/engine/engine_test.go

[Documentation](../README.md) · Source reference

The test program doubles as a fake engine when this variable is set.

## Signature

```
func TestMain(m *testing.M)
```

## Source

```
func TestMain(m *testing.M) {
	if os.Getenv("FAKE_ENGINE") == "" {
		os.Exit(m.Run())
	}
	sc := bufio.NewScanner(os.Stdin)
	for sc.Scan() {
		var r struct {
			ID     int
			Method string
			Params map[string]any
		}
		_ = json.Unmarshal(sc.Bytes(), &r)
		switch r.Method {
		case "echo":
			fmt.Printf("{\"id\":%d,\"event\":\"progress\",\"data\":\"working\"}\nnot json\n{\"id\":%d,\"result\":%q}\n", r.ID, r.ID, r.Params["text"])
		case "fail":
			fmt.Printf("{\"id\":%d,\"error\":\"no such file\"}\n", r.ID)
		case "die":
			os.Exit(3)
		}
	}
	os.Exit(0)
}
```

[ui/internal/engine/engine_test.go, lines 14 to 36](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine_test.go#L14-L36)

## See also

- [ui/internal/engine/engine_test.go](../source/ui-engine-engine-test.md)
