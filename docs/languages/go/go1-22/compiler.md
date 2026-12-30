# Introduction to Go 1.22: Compiler

[Profile-guided Optimization (PGO)](/doc/pgo) builds
can now devirtualize a higher proportion of calls than previously possible.
Most programs from a representative set of Go programs now see between 2 and
14% improvement at runtime from enabling PGO.

The compiler now interleaves devirtualization and inlining, so interface
method calls are better optimized.

Go 1.22 also includes a preview of an enhanced implementation of the compiler's inlining phase that uses heuristics to boost inlinability at call sites deemed "important" (for example, in loops) and discourage inlining at call sites deemed "unimportant" (for example, on panic paths).
Building with `GOEXPERIMENT=newinliner` enables the new call-site
heuristics; see [issue #61502](/issue/61502) for
more info and to provide feedback.

---
Source: The Go project, https://go.dev/doc/go1.22. Licence: BSD 3-Clause, text CC BY 4.0.
