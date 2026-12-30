# Errors

The predeclared type `error` is defined as

```go
type error interface {
	Error() string
}
```

It is the conventional interface for representing an error condition,
with the nil value representing no error.
For instance, a function to read data from a file might be declared:

```go
func Read(f *File, b []byte) (n int, err error)
```

---
Source: The Go project, https://go.dev/ref/spec. Licence: BSD 3-Clause, text CC BY 4.0.
