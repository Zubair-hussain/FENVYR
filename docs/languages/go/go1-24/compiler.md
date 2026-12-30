# Introduction to Go 1.24: Compiler

The compiler already disallowed defining new methods with receiver types that were
cgo-generated, but it was possible to circumvent that restriction via an alias type.
Go 1.24 now always reports an error if a receiver denotes a cgo-generated type,
whether directly or indirectly (through an alias type).

---
Source: The Go project, https://go.dev/doc/go1.24. Licence: BSD 3-Clause, text CC BY 4.0.
