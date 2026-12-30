# Finalizers

The `runtime` package provides
a `SetFinalizer` function that adds a finalizer to be called when
a particular object is no longer reachable by the program.
A call to `SetFinalizer(x, f)` is synchronized before the finalization call `f(x)`.

---
Source: The Go project, https://go.dev/ref/mem. Licence: BSD 3-Clause, text CC BY 4.0.
