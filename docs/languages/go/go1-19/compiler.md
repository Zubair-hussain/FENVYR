# Introduction to Go 1.19: Compiler

The compiler now uses
a [jump
table](https://en.wikipedia.org/wiki/Branch_table) to implement large integer and string switch statements.
Performance improvements for the switch statement vary but can be
on the order of 20% faster.
(`GOARCH=amd64` and `GOARCH=arm64` only)

The Go compiler now requires the `-p=importpath` flag to
build a linkable object file. This is already supplied by
the `go` command and by Bazel. Any other build systems
that invoke the Go compiler directly will need to make sure they
pass this flag as well.

The Go compiler no longer accepts the `-importmap`
flag. Build systems that invoke the Go compiler directly must use
the `-importcfg` flag instead.

---
Source: The Go project, https://go.dev/doc/go1.19. Licence: BSD 3-Clause, text CC BY 4.0.
