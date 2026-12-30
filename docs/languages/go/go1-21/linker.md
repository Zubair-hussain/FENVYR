# Introduction to Go 1.21: Linker

On windows/amd64, the linker (with help from the compiler) now emits
SEH unwinding data by default, which improves the integration
of Go applications with Windows debuggers and other tools.

In Go 1.21 the linker (with help from the compiler) is now capable of
deleting dead (unreferenced) global map variables, if the number of
entries in the variable initializer is sufficiently large, and if the
initializer expressions are side-effect free.

---
Source: The Go project, https://go.dev/doc/go1.21. Licence: BSD 3-Clause, text CC BY 4.0.
