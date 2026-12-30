# Goroutine destruction

The exit of a goroutine is not guaranteed to be synchronized before
any event in the program.
For example, in this program:

```go
var a string

func hello() {
	go func() { a = "hello" }()
	print(a)
}
```

the assignment to `a` is not followed by
any synchronization event, so it is not guaranteed to be
observed by any other goroutine.
In fact, an aggressive compiler might delete the entire `go` statement.

If the effects of a goroutine must be observed by another goroutine,
use a synchronization mechanism such as a lock or channel
communication to establish a relative ordering.

---
Source: The Go project, https://go.dev/ref/mem. Licence: BSD 3-Clause, text CC BY 4.0.
