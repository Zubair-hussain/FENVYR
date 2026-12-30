# Qualified identifiers

A qualified identifier is an identifier qualified with a package name prefix.
Both the package name and the identifier must not be
blank.

```go
QualifiedIdent = PackageName "." identifier .
```

A qualified identifier accesses an identifier in a different package, which
must be imported.
The identifier must be exported and
declared in the package block of that package.

```go
math.Sin // denotes the Sin function in package math
```

---
Source: The Go project, https://go.dev/ref/spec. Licence: BSD 3-Clause, text CC BY 4.0.
