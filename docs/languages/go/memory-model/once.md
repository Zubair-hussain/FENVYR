# Once

The `sync` package provides a safe mechanism for
initialization in the presence of multiple goroutines
through the use of the `Once` type.
Multiple threads can execute `once.Do(f)` for a particular `f`,
but only one will run `f()`, and the other calls block
until `f()` has returned.

The completion of a single call of `f()` from `once.Do(f)`
is synchronized before the return of any call of `once.Do(f)`.

In this program:

```go
var a string
var once sync.Once

func setup() {
	a = "hello, world"
}

func doprint() {
	once.Do(setup)
	print(a)
}

func twoprint() {
	go doprint()
	go doprint()
}
```

calling `twoprint` will call `setup` exactly
once.
The `setup` function will complete before either call
of `print`.
The result will be that `"hello, world"` will be printed
twice.

---
Source: The Go project, https://go.dev/ref/mem. Licence: BSD 3-Clause, text CC BY 4.0.
