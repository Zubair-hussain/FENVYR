# TestChatsAreKept in ui/internal/webapp/webapp_test.go

[Documentation](../README.md) · Source reference

## Signature

```
func TestChatsAreKept(t *testing.T)
```

## Source

```
func TestChatsAreKept(t *testing.T) {
	t.Setenv("FENVYR_HOME", t.TempDir())
	a := app(&fake{})
	if w := ask(a, "PUT", "/api/chat/abcdef123456", `{"title":"Fox","project":"p","items":[{"text":"hi"}]}`); w.Code != 204 {
		t.Fatal(w.Code, w.Body)
	}
	if w := ask(a, "GET", "/api/home", ""); !strings.Contains(w.Body.String(), `"title":"Fox"`) {
		t.Error("the chat is not listed", w.Body)
	}
	if w := ask(a, "GET", "/api/chat/abcdef123456", ""); !strings.Contains(w.Body.String(), `"text":"hi"`) {
		t.Error("the chat came back without its messages", w.Body)
	}
	ask(a, "DELETE", "/api/chat/abcdef123456", "")
	if w := ask(a, "GET", "/api/chat/abcdef123456", ""); w.Code != 404 {
		t.Error("the chat was not deleted")
	}
	for _, id := range []string{"..%2f..%2fx", "short", "ABCDEF123456"} {
		if w := ask(a, "PUT", "/api/chat/"+id, `{}`); w.Code == 204 {
			t.Errorf("%s was accepted as a chat name", id)
		}
	}
}
```

[ui/internal/webapp/webapp_test.go, lines 156 to 177](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp_test.go#L156-L177)

## See also

- [ui/internal/webapp/webapp_test.go](../source/ui-webapp-webapp-test.md)
