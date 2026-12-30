# DRAFT RELEASE NOTES: Compiler

[Generic type aliases](/ref/spec#Alias_declarations) were introduced in
[Go 1.24](/doc/go1.24#language), but due to an oversight, the compiler and
[`go/types`](/pkg/go/types) checked for language version Go 1.23 instead of Go 1.24.
Starting with Go 1.28, declaring a generic type alias requires language
version Go 1.24 or later. Packages targeting Go 1.23 (for instance, via
`go 1.23` in `go.mod`) that declare generic type aliases will now be
rejected unless updated to at least `go 1.24`.
See [issue #83032](/issue/83032).

The compiler now rejects the conversion of a value to an interface type
if the type contains [`runtime/cgo.Incomplete`](/pkg/runtime/cgo#Incomplete), such as a C struct type
that is declared but not defined. Go does not necessarily have complete
size or layout information for these types, so they must not be
allocated on the Go heap, or copied by Go. A pointer to such a value can
still be converted to an interface type.

---
Source: The Go project, https://go.dev/doc/go1.28. Licence: BSD 3-Clause, text CC BY 4.0.
