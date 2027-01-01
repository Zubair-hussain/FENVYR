# TestManyCallsAtOnceGetTheirOwnAnswers in…

[Documentation](../README.md) · Source reference

## Signature

```
func TestManyCallsAtOnceGetTheirOwnAnswers(t *testing.T)
```

## Source

```
func TestManyCallsAtOnceGetTheirOwnAnswers(t *testing.T) {
	c := fake(t)
	var wg sync.WaitGroup
	for i := range 50 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			want := fmt.Sprintf("%q", fmt.Sprint(i))
			if r, err := c.Call("echo", map[string]any{"text": fmt.Sprint(i)}, nil); err != nil || string(r) != want {
				t.Errorf("got %s %v, want %s", r, err, want)
			}
		}()
	}
	wg.Wait()
}
```

[ui/internal/engine/engine_test.go, lines 62 to 76](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/engine/engine_test.go#L62-L76)

## See also

- [ui/internal/engine/engine_test.go](../source/ui-engine-engine-test.md)
