# Introduction to Go 1.16: Linker

This release includes additional improvements to the Go linker,
reducing linker resource usage (both time and memory) and improving
code robustness/maintainability. These changes form the second half
of a two-release project to
[modernize the Go
linker](/s/better-linker).

The linker changes in 1.16 extend the 1.15 improvements to all
supported architecture/OS combinations (the 1.15 performance improvements
were primarily focused on `ELF`-based OSes and
`amd64` architectures). For a representative set of
large Go programs, linking is 20-25% faster than 1.15 and requires
5-15% less memory on average for `linux/amd64`, with larger
improvements for other architectures and OSes. Most binaries are
also smaller as a result of more aggressive symbol pruning.

On Windows, `go build -buildmode=c-shared` now generates Windows
ASLR DLLs by default. ASLR can be disabled with `--ldflags=-aslr=false`.

---
Source: The Go project, https://go.dev/doc/go1.16. Licence: BSD 3-Clause, text CC BY 4.0.
