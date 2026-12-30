# Package clause

A package clause begins each source file and defines the package
to which the file belongs.

```go
PackageClause = "package" PackageName .
PackageName   = identifier .
```

The PackageName must not be the blank identifier.

```go
package math
```

A set of files sharing the same PackageName form the implementation of a package.
An implementation may require that all source files for a package inhabit the same directory.

---
Source: The Go project, https://go.dev/ref/spec. Licence: BSD 3-Clause, text CC BY 4.0.
