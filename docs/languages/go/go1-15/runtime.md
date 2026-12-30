# Introduction to Go 1.15: Runtime

If `panic` is invoked with a value whose type is derived from any
of: `bool`, `complex64`, `complex128`, `float32`, `float64`,
`int`, `int8`, `int16`, `int32`, `int64`, `string`,
`uint`, `uint8`, `uint16`, `uint32`, `uint64`, `uintptr`,
then the value will be printed, instead of just its address.
Previously, this was only true for values of exactly these types.

On a Unix system, if the `kill` command
or `kill` system call is used to send
a `SIGSEGV`, `SIGBUS`,
or `SIGFPE` signal to a Go program, and if the signal
is not being handled via
[`os/signal.Notify`](/pkg/os/signal/#Notify),
the Go program will now reliably crash with a stack trace.
In earlier releases the behavior was unpredictable.

Allocation of small objects now performs much better at high core
counts, and has lower worst-case latency.

Converting a small integer value into an interface value no longer
causes allocation.

Non-blocking receives on closed channels now perform as well as
non-blocking receives on open channels.

---
Source: The Go project, https://go.dev/doc/go1.15. Licence: BSD 3-Clause, text CC BY 4.0.
