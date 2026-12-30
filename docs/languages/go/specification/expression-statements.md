# Expression statements

With the exception of specific built-in functions,
function and method calls and
receive operations
can appear in statement context. Such statements may be parenthesized.

```go
ExpressionStmt = Expression .
```

The following built-in functions are not permitted in statement context:

```go
append cap complex imag len make max min new real
unsafe.Add unsafe.Alignof unsafe.Offsetof unsafe.Sizeof unsafe.Slice unsafe.SliceData unsafe.String unsafe.StringData
```

```go
h(x+y)
f.Close()
<-ch
(<-ch)
len("foo")  // illegal if len is the built-in function
```

---
Source: The Go project, https://go.dev/ref/spec. Licence: BSD 3-Clause, text CC BY 4.0.
