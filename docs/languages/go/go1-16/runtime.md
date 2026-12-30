# Introduction to Go 1.16: Runtime

The new [`runtime/metrics`](/pkg/runtime/metrics/) package
introduces a stable interface for reading
implementation-defined metrics from the Go runtime.
It supersedes existing functions like
[`runtime.ReadMemStats`](/pkg/runtime/#ReadMemStats)
and
[`debug.GCStats`](/pkg/runtime/debug/#GCStats)
and is significantly more general and efficient.
See the package documentation for more details.

Setting the `GODEBUG` environment variable
to `inittrace=1` now causes the runtime to emit a single
line to standard error for each package `init`,
summarizing its execution time and memory allocation. This trace can
be used to find bottlenecks or regressions in Go startup
performance.
The [`GODEBUG`
documentation](/pkg/runtime/#hdr-Environment_Variables) describes the format.

On Linux, the runtime now defaults to releasing memory to the
operating system promptly (using `MADV_DONTNEED`), rather
than lazily when the operating system is under memory pressure
(using `MADV_FREE`). This means process-level memory
statistics like RSS will more accurately reflect the amount of
physical memory being used by Go processes. Systems that are
currently using `GODEBUG=madvdontneed=1` to improve
memory monitoring behavior no longer need to set this environment
variable.

Go 1.16 fixes a discrepancy between the race detector and
the [Go memory model](/ref/mem). The race detector now
more precisely follows the channel synchronization rules of the
memory model. As a result, the detector may now report races it
previously missed.

---
Source: The Go project, https://go.dev/doc/go1.16. Licence: BSD 3-Clause, text CC BY 4.0.
