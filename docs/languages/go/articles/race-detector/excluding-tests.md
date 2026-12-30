# Introduction: Excluding Tests

When you build with `-race` flag, the `go` command defines additional
build tag `race`.
You can use the tag to exclude some code and tests when running the race detector.
Some examples:

```go
// +build !race

package foo

// The test contains a data race. See issue 123.
func TestFoo(t *testing.T) {
	// ...
}

// The test fails under the race detector due to timeouts.
func TestBar(t *testing.T) {
	// ...
}

// The test takes too long under the race detector.
func TestBaz(t *testing.T) {
	// ...
}
```

---
Source: The Go project, https://go.dev/doc/articles/race_detector. Licence: BSD 3-Clause, text CC BY 4.0.
