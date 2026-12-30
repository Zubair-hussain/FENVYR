# Introduction to Go 1.26: Compiler

The compiler can now allocate the backing store for slices on the stack in more
situations, which improves performance. If this change is causing trouble, the
[bisect tool](https://pkg.go.dev/golang.org/x/tools/cmd/bisect) can be used to
find the allocation causing trouble using the `-compile=variablemake` flag. All
such new stack allocations can also be turned off using
`-gcflags=all=-d=variablemakehash=n`.
If you encounter issues with this optimization, please [file an issue](/issue/new).

---
Source: The Go project, https://go.dev/doc/go1.26. Licence: BSD 3-Clause, text CC BY 4.0.
