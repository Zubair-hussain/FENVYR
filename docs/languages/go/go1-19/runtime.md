# Introduction to Go 1.19: Runtime

The runtime now includes support for a soft memory limit. This memory limit
includes the Go heap and all other memory managed by the runtime, and
excludes external memory sources such as mappings of the binary itself,
memory managed in other languages, and memory held by the operating system on
behalf of the Go program. This limit may be managed via
[`runtime/debug.SetMemoryLimit`](/pkg/runtime/debug/#SetMemoryLimit)
or the equivalent
[`GOMEMLIMIT`](/pkg/runtime/#hdr-Environment_Variables)
environment variable. The limit works in conjunction with
[`runtime/debug.SetGCPercent`](/pkg/runtime/debug/#SetGCPercent)
/ [`GOGC`](/pkg/runtime/#hdr-Environment_Variables),
and will be respected even if `GOGC=off`, allowing Go programs to
always make maximal use of their memory limit, improving resource efficiency
in some cases. See [the GC guide](/doc/gc-guide) for
a detailed guide explaining the soft memory limit in more detail, as well as
a variety of common use-cases and scenarios. Please note that small memory
limits, on the order of tens of megabytes or less, are less likely to be
respected due to external latency factors, such as OS scheduling. See
[issue 52433](/issue/52433) for more details. Larger
memory limits, on the order of hundreds of megabytes or more, are stable and
production-ready.

In order to limit the effects of GC thrashing when the program's live heap
size approaches the soft memory limit, the Go runtime also attempts to limit
total GC CPU utilization to 50%, excluding idle time, choosing to use more
memory over preventing application progress. In practice, we expect this limit
to only play a role in exceptional cases, and the new
[runtime metric](/pkg/runtime/metrics/#hdr-Supported_metrics)
`/gc/limiter/last-enabled:gc-cycle` reports when this last
occurred.

The runtime now schedules many fewer GC worker goroutines on idle operating
system threads when the application is idle enough to force a periodic GC
cycle.

The runtime will now allocate initial goroutine stacks based on the historic
average stack usage of goroutines. This avoids some of the early stack growth
and copying needed in the average case in exchange for at most 2x wasted
space on below-average goroutines.

On Unix operating systems, Go programs that import package
[os](/pkg/os/) now automatically increase the open file limit
(`RLIMIT_NOFILE`) to the maximum allowed value;
that is, they change the soft limit to match the hard limit.
This corrects artificially low limits set on some systems for compatibility with very old C programs using the
[_select_](https://en.wikipedia.org/wiki/Select_(Unix)) system call.
Go programs are not helped by that limit, and instead even simple programs like `gofmt`
often ran out of file descriptors on such systems when processing many files in parallel.
One impact of this change is that Go programs that in turn execute very old C programs in child processes
may run those programs with too high a limit.
This can be corrected by setting the hard limit before invoking the Go program.

Unrecoverable fatal errors (such as concurrent map writes, or unlock of
unlocked mutexes) now print a simpler traceback excluding runtime metadata
(equivalent to a fatal panic) unless `GOTRACEBACK=system` or
`crash`. Runtime-internal fatal error tracebacks always include
full metadata regardless of the value of `GOTRACEBACK`

Support for debugger-injected function calls has been added on ARM64,
enabling users to call functions from their binary in an interactive
debugging session when using a debugger that is updated to make use of this
functionality.

The [address sanitizer support added in Go 1.18](/doc/go1.18#go-build-asan)
now handles function arguments and global variables more precisely.

---
Source: The Go project, https://go.dev/doc/go1.19. Licence: BSD 3-Clause, text CC BY 4.0.
