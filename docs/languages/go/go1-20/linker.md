# Introduction to Go 1.20: Linker

On Linux, the linker now selects the dynamic interpreter for `glibc`
or `musl` at link time.

On Windows, the Go linker now supports modern LLVM-based C toolchains.

Go 1.20 uses `go:` and `type:` prefixes for compiler-generated
symbols rather than `go.` and `type.`.
This avoids confusion for user packages whose name starts with `go.`.
The [`debug/gosym`](/pkg/debug/gosym) package understands
this new naming convention for binaries built with Go 1.20 and newer.

---
Source: The Go project, https://go.dev/doc/go1.20. Licence: BSD 3-Clause, text CC BY 4.0.
