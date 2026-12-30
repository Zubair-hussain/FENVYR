# Introduction to Go 1.14: Runtime

This release improves the performance of most uses
of `defer` to incur almost zero overhead compared to
calling the deferred function directly.
As a result, `defer` can now be used in
performance-critical code without overhead concerns.

Goroutines are now asynchronously preemptible.
As a result, loops without function calls no longer potentially
deadlock the scheduler or significantly delay garbage collection.
This is supported on all platforms except `windows/arm`,
`darwin/arm`, `js/wasm`, and
`plan9/*`.

A consequence of the implementation of preemption is that on Unix
systems, including Linux and macOS systems, programs built with Go
1.14 will receive more signals than programs built with earlier
releases.
This means that programs that use packages
like [`syscall`](/pkg/syscall/)
or [`golang.org/x/sys/unix`](https://godoc.org/golang.org/x/sys/unix)
will see more slow system calls fail with `EINTR` errors.
Those programs will have to handle those errors in some way, most
likely looping to try the system call again. For more
information about this
see [`man
  7 signal`](https://man7.org/linux/man-pages/man7/signal.7.html) for Linux systems or similar documentation for
other systems.

The page allocator is more efficient and incurs significantly less
lock contention at high values of `GOMAXPROCS`.
This is most noticeable as lower latency and higher throughput for
large allocations being done in parallel and at a high rate.

Internal timers, used by
[`time.After`](/pkg/time/#After),
[`time.Tick`](/pkg/time/#Tick),
[`net.Conn.SetDeadline`](/pkg/net/#Conn),
and friends, are more efficient, with less lock contention and fewer
context switches.
This is a performance improvement that should not cause any user
visible changes.

---
Source: The Go project, https://go.dev/doc/go1.14. Licence: BSD 3-Clause, text CC BY 4.0.
