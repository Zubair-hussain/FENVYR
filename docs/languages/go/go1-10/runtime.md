# Introduction to Go 1.10: Runtime

The behavior of nested calls to
[`LockOSThread`](/pkg/runtime/#LockOSThread) and
[`UnlockOSThread`](/pkg/runtime/#UnlockOSThread)
has changed.
These functions control whether a goroutine is locked to a specific operating system thread,
so that the goroutine only runs on that thread, and the thread only runs that goroutine.
Previously, calling `LockOSThread` more than once in a row
was equivalent to calling it once, and a single `UnlockOSThread`
always unlocked the thread.
Now, the calls nest: if `LockOSThread` is called multiple times,
`UnlockOSThread` must be called the same number of times
in order to unlock the thread.
Existing code that was careful not to nest these calls will remain correct.
Existing code that incorrectly assumed the calls nested will become correct.
Most uses of these functions in public Go source code falls into the second category.

Because one common use of `LockOSThread` and `UnlockOSThread`
is to allow Go code to reliably modify thread-local state (for example, Linux or Plan 9 name spaces),
the runtime now treats locked threads as unsuitable for reuse or for creating new threads.

Stack traces no longer include implicit wrapper functions (previously marked ``),
unless a fault or panic happens in the wrapper itself.
As a result, skip counts passed to functions like [`Caller`](/pkg/runtime/#Caller)
should now always match the structure of the code as written, rather than depending on
optimization decisions and implementation details.

The garbage collector has been modified to reduce its impact on allocation latency.
It now uses a smaller fraction of the overall CPU when running, but it may run more of the time.
The total CPU consumed by the garbage collector has not changed significantly.

The [`GOROOT`](/pkg/runtime/#GOROOT) function
now defaults (when the `$GOROOT` environment variable is not set)
to the `GOROOT` or `GOROOT_FINAL` in effect
at the time the calling program was compiled.
Previously it used the `GOROOT` or `GOROOT_FINAL` in effect
at the time the toolchain that compiled the calling program was compiled.

There is no longer a limit on the [`GOMAXPROCS`](/pkg/runtime/#GOMAXPROCS) setting.
(In Go 1.9 the limit was 1024.)

---
Source: The Go project, https://go.dev/doc/go1.10. Licence: BSD 3-Clause, text CC BY 4.0.
