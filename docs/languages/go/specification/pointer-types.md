# Pointer types

A pointer type denotes the set of all pointers to variables of a given
type, called the base type of the pointer.
The value of an uninitialized pointer is `nil`.

```go
PointerType = "*" BaseType .
BaseType    = Type .
```

```go
*Point
*[4]int
```

---
Source: The Go project, https://go.dev/ref/spec. Licence: BSD 3-Clause, text CC BY 4.0.
