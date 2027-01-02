# TestFigmaDescribesAFrame in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestFigmaDescribesAFrame(t *testing.T)
```

## Source

```
func TestFigmaDescribesAFrame(t *testing.T) {
	var at string
	h, _, _ := services(t, map[string]http.HandlerFunc{
		"GET /figma/files/{key}": func(w http.ResponseWriter, r *http.Request) {
			switch {
			case r.Header.Get("X-Figma-Token") != "good":
				refuse(403, `{"status":403,"err":"Invalid token"}`)(w, r)
			case r.PathValue("key") == "fenvyr":
				refuse(404, `{"status":404,"err":"Not found"}`)(w, r)
			default:
				say(`{"name":"Shop","document":{"children":[{"name":"Page 1","children":[{"name":"Home","absoluteBoundingBox":{"width":390,"height":844}}]}]}}`)(w, r)
			}
		},
		"GET /figma/files/Abc123/nodes": say(`{"name":"Shop","nodes":{"1:2":{"document":{"name":"Home","type":"FRAME","layoutMode":"VERTICAL","itemSpacing":16,"absoluteBoundingBox":{"width":390,"height":844},"fills":[{"type":"SOLID","color":{"r":1,"g":0.5,"b":0}}],"children":[
			{"name":"Title","type":"TEXT","characters":"Buy bread","style":{"fontFamily":"Inter","fontWeight":600,"fontSize":24}},{"name":"Hidden","type":"TEXT","visible":false,"characters":"Hidden words"}]}}}}`),
		"GET /figma/images/Abc123": func(w http.ResponseWriter, r *http.Request) { say(`{"images":{"1:2":"`+at+`/frame.png"}}`)(w, r) },
		"GET /frame.png":           say(picture),
	})
	at = testing_
	if err := join(h, "figma", map[string]any{"key": "bad"}); err == nil {
		t.Error("a bad token was accepted")
	}
	if err := join(h, "figma", map[string]any{"key": "good"}); err != nil {
		t.Fatal(err)
	}
	r, _, err := run(h, "figma", "https://www.figma.com/design/Abc123/Shop?node-id=1-2&t=x")
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{"#ff8000", "Inter 600, 24 px", "Buy bread", "vertical with gap 16", "390 x 844"} {
		if !strings.Contains(r.Answer, want) {
			t.Errorf("%q is missing in %s", want, r.Answer)
		}
	}
	if b, _ := os.ReadFile(r.File); strings.Contains(r.Answer, "Hidden words") || string(b) != picture || r.Name != filepath.Base(r.File) {
		t.Errorf("%+v", r)
	}
	if r, _, err = run(h, "figma", "https://figma.com/file/Abc123/Shop"); err != nil || !strings.Contains(r.Answer, "Home, 390 x 844") {
		t.Error(r.Answer, err)
	}
	for _, bad := range []string{"", "hello", "https://evil.example/design/Abc123", "https://www.figma.com/design/Abc123?node-id=1%2F2"} {
		if _, _, err := run(h, "figma", bad); err == nil {
			t.Errorf("%q was accepted", bad)
		}
	}
}
```

[ui/internal/connect/connect_test.go, lines 306 to 351](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect_test.go#L306-L351)

## See also

- [ui/internal/connect/connect_test.go](../source/ui-connect-connect-test.md)
