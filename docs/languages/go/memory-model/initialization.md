# Initialization

Program initialization runs in a single goroutine,
but that goroutine may create other goroutines,
which run concurrently.

If a package `p` imports package `q`, the completion of
`q`'s `init` functions happens before the start of any of `p`'s.

The completion of all `init` functions is synchronized before
the start of the function `main.main`.

---
Source: The Go project, https://go.dev/ref/mem. Licence: BSD 3-Clause, text CC BY 4.0.
