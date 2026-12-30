# Introduction to Go 1.15: Compiler

Package `unsafe`'s [safety
rules](/pkg/unsafe/#Pointer) allow converting an `unsafe.Pointer`
into `uintptr` when calling certain
functions. Previously, in some cases, the compiler allowed multiple
chained conversions (for example, `syscall.Syscall(…,`
`uintptr(uintptr(ptr)),` `…)`). The compiler
now requires exactly one conversion. Code that used multiple
conversions should be updated to satisfy the safety rules.

Go 1.15 reduces typical binary sizes by around 5% compared to Go
1.14 by eliminating certain types of GC metadata and more
aggressively eliminating unused type metadata.

The toolchain now mitigates
[Intel
CPU erratum SKX102](https://www.intel.com/content/www/us/en/support/articles/000055650/processors.html) on `GOARCH=amd64` by aligning
functions to 32 byte boundaries and padding jump instructions. While
this padding increases binary sizes, this is more than made up for
by the binary size improvements mentioned above.

Go 1.15 adds a `-spectre` flag to both the
compiler and the assembler, to allow enabling Spectre mitigations.
These should almost never be needed and are provided mainly as a
“defense in depth” mechanism.
See the [Spectre wiki page](/wiki/Spectre) for details.

The compiler now rejects `//go:` compiler directives that
have no meaning for the declaration they are applied to with a
"misplaced compiler directive" error. Such misapplied directives
were broken before, but were silently ignored by the compiler.

The compiler's `-json` optimization logging now reports
large (>= 128 byte) copies and includes explanations of escape
analysis decisions.

---
Source: The Go project, https://go.dev/doc/go1.15. Licence: BSD 3-Clause, text CC BY 4.0.
