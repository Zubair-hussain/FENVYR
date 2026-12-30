# Introduction to Go 1.27: Runtime

Tracebacks for modules with `go` directives configuring Go 1.27 or later will now
include [`runtime/pprof`](https://pkg.go.dev/runtime/pprof) goroutine labels in
the header line. This behavior can be disabled with `tracebacklabels=0` `GODEBUG` setting
(added in [Go 1.26](/doc/godebug#go-126)). This opt-out is expected to be
kept indefinitely in case goroutine labels acquire sensitive information that
shouldn't be made available in tracebacks.

The `asynctimerchan` `GODEBUG` setting (added in [Go 1.23](/doc/godebug#go-123))
has been removed permanently. Channels created by package [time](https://pkg.go.dev/time)
are now always unbuffered (synchronous), irrespective of `GODEBUG` settings.

### Faster memory allocation

The compiler now generates calls to size-specialized memory allocation
routines, reducing the cost of some small (<80 byte) memory allocations by
up to 30%.
Improvements vary depending on the workload, but the overall improvement is
expected to be ~1% in real allocation-heavy programs.
This causes the binary size to increase by about 60 KB (independent of the
workload).
Please [file an issue](/issue/new) if you notice any regressions.
You may set `GOEXPERIMENT=nosizespecializedmalloc` at build time to disable
it.
This opt-out setting is expected to be removed in Go 1.28.

### Goroutine leak profile

A new profile type that reports leaked goroutines, previously available
as an experiment in [Go 1.26](/doc/go1.26#goroutineleak-profiles), is now
generally available.
The new profile type, named `goroutineleak`, is supported in the
[`runtime/pprof`](/pkg/runtime/pprof) package.
It is also available as the [`net/http/pprof`](/pkg/net/http/pprof)
endpoint `/debug/pprof/goroutineleak`.

A *leaked* goroutine is a goroutine blocked on some concurrency primitive
(channels, [`sync.Mutex`](/pkg/sync#Mutex), [`sync.Cond`](/pkg/sync#Cond), etc)
that cannot possibly become unblocked.
The runtime detects leaked goroutines using the garbage collector: if a
goroutine G is blocked on concurrency primitive P, and P is unreachable from
any runnable goroutine or any goroutine that *those* could unblock, then P
cannot be unblocked, so goroutine G can never wake up.
While it is impossible to detect permanently blocked goroutines in all cases,
this approach detects a large class of such leaks.

Because this technique builds on reachability, the runtime may fail to identify
leaks caused by blocking on concurrency primitives reachable through global
variables or the local variables of runnable goroutines.

See [Go 1.26 release notes](/doc/go1.26#goroutineleak-profiles) for an example.

Special thanks to Vlad Saioc at Uber for contributing this work.

The `goroutineleakprofile` `GOEXPERIMENT` setting is now deleted.

---
Source: The Go project, https://go.dev/doc/go1.27. Licence: BSD 3-Clause, text CC BY 4.0.
