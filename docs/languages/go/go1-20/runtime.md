# Introduction to Go 1.20: Runtime

Some of the garbage collector's internal data structures were reorganized to
be both more space and CPU efficient.
This change reduces memory overheads and improves overall CPU performance by
up to 2%.

The garbage collector behaves less erratically with respect to goroutine
assists in some circumstances.

Go 1.20 adds a new `runtime/coverage` package
containing APIs for writing coverage profile data at
runtime from long-running and/or server programs that
do not terminate via `os.Exit()`.

---
Source: The Go project, https://go.dev/doc/go1.20. Licence: BSD 3-Clause, text CC BY 4.0.
