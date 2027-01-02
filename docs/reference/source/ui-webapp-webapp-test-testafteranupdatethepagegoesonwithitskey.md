# TestAfterAnUpdateThePageGoesOnWithItsKey in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestAfterAnUpdateThePageGoesOnWithItsKey(t *testing.T)
```

## Source

```
func TestAfterAnUpdateThePageGoesOnWithItsKey(t *testing.T) {
	t.Setenv("FENVYR_NO_UPDATE", "1")
	t.Setenv("FENVYR_HOME", t.TempDir())
	// serve starts a version and returns its address and how it ended.
	serve := func(port, key string) (*App, string, chan error) {
		a, at, end := New(&fake{}, ".", nil), make(chan string, 1), make(chan error, 1)
		go func() { end <- Serve(context.Background(), a, port, key, func(u string) { at <- u }) }()
		select {
		case u := <-at:
			return a, u, end
		case err := <-end:
			t.Fatal(err)
		}
		return nil, "", nil
	}
	old, first, ended := serve("0", "")
	u, _ := url.Parse(first)
	signed := func() *http.Request {
		r, _ := http.NewRequest("GET", "http://"+u.Host+"/api/update", nil)
		sign(r, u.Fragment, "", 0)
		return r
	}
	request := func(r *http.Request) int {
		res, err := http.DefaultClient.Do(r)
		if err != nil {
			t.Fatal(err)
		}
		res.Body.Close()
		return res.StatusCode
	}
	if request(signed()) != 200 {
		t.Fatal("the first version does not answer")
	}
	before := signed()
	time.Sleep(5 * time.Millisecond)
	old.again <- struct{}{}
	err := <-ended
	var again *Restart
	if !errors.As(err, &again) || !errors.Is(err, update.ErrRestart) || again.Key != u.Fragment {
		t.Fatal(err)
	}
	if _, port, _ := net.SplitHostPort(u.Host); port != strconv.Itoa(again.Port) {
		t.Fatal("another port", again.Port)
	}
	next, second, _ := serve(strconv.Itoa(again.Port), again.Key)
	if second != first {
		t.Error("the address changed", first, second)
	}
	if request(signed()) != 200 {
		t.Error("the page was shut out")
	}
	// The new version does not know which codes the old one has seen.
	if request(before) != 403 {
		t.Error("a code from before the update was accepted")
	}
	next.again <- struct{}{}
}
```

[ui/internal/webapp/webapp_test.go, lines 258 to 314](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/webapp/webapp_test.go#L258-L314)

## See also

- [ui/internal/webapp/webapp_test.go](../source/ui-webapp-webapp-test.md)
