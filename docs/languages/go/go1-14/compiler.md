# Introduction to Go 1.14: Compiler

This release adds `-d=checkptr` as a compile-time option
for adding instrumentation to check that Go code is following
`unsafe.Pointer` safety rules dynamically.
This option is enabled by default (except on Windows) with
the `-race` or `-msan` flags, and can be
disabled with `-gcflags=all=-d=checkptr=0`.
Specifically, `-d=checkptr` checks the following:

 1. When converting `unsafe.Pointer` to `*T`,
    the resulting pointer must be aligned appropriately
    for `T`.
 2. If the result of pointer arithmetic points into a Go heap object,
    one of the `unsafe.Pointer`-typed operands must point
    into the same object.

Using `-d=checkptr` is not currently recommended on
Windows because it causes false alerts in the standard library.

The compiler can now emit machine-readable logs of key optimizations
using the `-json` flag, including inlining, escape
analysis, bounds-check elimination, and nil-check elimination.

Detailed escape analysis diagnostics (`-m=2`) now work again.
This had been dropped from the new escape analysis implementation in
the previous release.

All Go symbols in macOS binaries now begin with an underscore,
following platform conventions.

This release includes experimental support for compiler-inserted
coverage instrumentation for fuzzing.
See [issue 14565](/issue/14565) for more
details.
This API may change in future releases.

Bounds check elimination now uses information from slice creation and can
eliminate checks for indexes with types smaller than `int`.

---
Source: The Go project, https://go.dev/doc/go1.14. Licence: BSD 3-Clause, text CC BY 4.0.
