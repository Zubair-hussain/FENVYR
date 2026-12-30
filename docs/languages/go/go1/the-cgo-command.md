# Introduction to Go 1: The cgo command

In Go 1, the [cgo command](/cmd/cgo)
uses a different `_cgo_export.h`
file, which is generated for packages containing `//export` lines.
The `_cgo_export.h` file now begins with the C preamble comment,
so that exported function definitions can use types defined there.
This has the effect of compiling the preamble multiple times, so a
package using `//export` must not put function definitions
or variable initializations in the C preamble.

---
Source: The Go project, https://go.dev/doc/go1. Licence: BSD 3-Clause, text CC BY 4.0.
