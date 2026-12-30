# Introduction to Go 1.13: Runtime

Out of range panic messages now include the index that was out of
bounds and the length (or capacity) of the slice. For
example, `s[3]` on a slice of length 1 will panic with
"runtime error: index out of range [3] with length 1".

This release improves performance of most uses of `defer`
by 30%.

The runtime is now more aggressive at returning memory to the
operating system to make it available to co-tenant applications.
Previously, the runtime could retain memory for five or more minutes
following a spike in the heap size. It will now begin returning it
promptly after the heap shrinks. However, on many OSes, including
Linux, the OS itself reclaims memory lazily, so process RSS will not
decrease until the system is under memory pressure.

---
Source: The Go project, https://go.dev/doc/go1.13. Licence: BSD 3-Clause, text CC BY 4.0.
