# Introduction to Go 1.12: Runtime

Go 1.12 significantly improves the performance of sweeping when a
large fraction of the heap remains live. This reduces allocation
latency immediately following a garbage collection.

The Go runtime now releases memory back to the operating system more
aggressively, particularly in response to large allocations that
can't reuse existing heap space.

The Go runtime's timer and deadline code is faster and scales better
with higher numbers of CPUs. In particular, this improves the
performance of manipulating network connection deadlines.

On Linux, the runtime now uses `MADV_FREE` to release unused
memory. This is more efficient but may result in higher reported
RSS. The kernel will reclaim the unused data when it is needed.
To revert to the Go 1.11 behavior (`MADV_DONTNEED`), set the
environment variable `GODEBUG=madvdontneed=1`.

Adding cpu._extension_=off to the
[GODEBUG](/doc/diagnostics.html#godebug) environment
variable now disables the use of optional CPU instruction
set extensions in the standard library and runtime. This is not
yet supported on Windows.

Go 1.12 improves the accuracy of memory profiles by fixing
overcounting of large heap allocations.

Tracebacks, `runtime.Caller`,
and `runtime.Callers` no longer include
compiler-generated initialization functions. Doing a traceback
during the initialization of a global variable will now show a
function named `PKG.init.ializers`.

---
Source: The Go project, https://go.dev/doc/go1.12. Licence: BSD 3-Clause, text CC BY 4.0.
