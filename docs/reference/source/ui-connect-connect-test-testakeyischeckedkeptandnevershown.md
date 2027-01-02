# TestAKeyIsCheckedKeptAndNeverShown in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestAKeyIsCheckedKeptAndNeverShown(t *testing.T)
```

## Source

```
func TestAKeyIsCheckedKeptAndNeverShown(t *testing.T) {
	h, _, _ := services(t, map[string]http.HandlerFunc{"GET /openai/models": func(w http.ResponseWriter, r *http.Request) {
		if r.Header.Get("Authorization") != "Bearer good-key" {
			refuse(401, `{"error":{"message":"Incorrect API key"}}`)(w, r)
			return
		}
		say(`{"data":[]}`)(w, r)
	}})
	for _, bad := range []string{"", "two words", "wrong"} {
		if err := join(h, "openai", map[string]any{"key": bad}); err == nil {
			t.Errorf("%q was accepted", bad)
		}
	}
	if _, err := os.Stat(keysFile()); err == nil {
		t.Error("a bad key was kept")
	}
	if err := join(h, "openai", map[string]any{"key": " good-key\n"}); err != nil {
		t.Fatal(err)
	}
	raw, err := h.Call("plugins", nil, nil)
	if err != nil || strings.Contains(string(raw), "good-key") {
		t.Error("the key was shown", err)
	}
	var got struct {
		Connectors []struct {
			Name string
			On   bool
		}
	}
	_ = json.Unmarshal(raw, &got)
	if len(got.Connectors) != len(Services) || got.Connectors[1].Name != "openai" || !got.Connectors[1].On || got.Connectors[0].On {
		t.Errorf("%+v", got)
	}
	if st, err := os.Stat(keysFile()); err != nil || runtime.GOOS != "windows" && st.Mode().Perm() != 0o600 {
		t.Error("others can read the keys", err)
	}
	if _, err := h.Call("disconnect", map[string]any{"name": "openai"}, nil); err != nil || keys(openai) != nil {
		t.Error("it is still connected", err)
	}
	if b, _ := os.ReadFile(keysFile()); strings.Contains(string(b), "good-key") {
		t.Error("the key is still on disk")
	}
	t.Setenv("OPENAI_API_KEY", "from-outside")
	if s := states()[1]; !s.On || s.From != "OPENAI_API_KEY" {
		t.Errorf("the variable was not used: %+v", s)
	}
}
```

[ui/internal/connect/connect_test.go, lines 113 to 159](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go#L113-L159)

## See also

- [ui/internal/connect/connect_test.go](../source/ui-connect-connect-test.md)
