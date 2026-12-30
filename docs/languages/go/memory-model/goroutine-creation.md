# Goroutine creation

The `go` statement that starts a new goroutine
is synchronized before the start of the goroutine's execution.

For example, in this program:

```go
var a string

func f() {
	print(a)
}

func hello() {
	a = "hello, world"
	go f()
}
```

calling `hello` will print `"hello, world"`
at some point in the future (perhaps after `hello` has returned).

---
Source: The Go project, https://go.dev/ref/mem. Licence: BSD 3-Clause, text CC BY 4.0.
