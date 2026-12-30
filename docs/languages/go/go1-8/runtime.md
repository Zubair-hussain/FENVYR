# Introduction to Go 1.8: Runtime

### Argument Liveness

The garbage collector no longer considers
arguments live throughout the entirety of a function. For more
information, and for how to force a variable to remain live, see
the [`runtime.KeepAlive`](/pkg/runtime/#KeepAlive)
function added in Go 1.7.

_Updating:_
Code that sets a finalizer on an allocated object may need to add
calls to `runtime.KeepAlive` in functions or methods
using that object.
Read the
[`KeepAlive`
documentation](/pkg/runtime/#KeepAlive) and its example for more details.

### Concurrent Map Misuse

In Go 1.6, the runtime
[added lightweight,
best-effort detection of concurrent misuse of maps](/doc/go1.6#runtime). This release
improves that detector with support for detecting programs that
concurrently write to and iterate over a map.

As always, if one goroutine is writing to a map, no other goroutine should be
reading (which includes iterating) or writing the map concurrently.
If the runtime detects this condition, it prints a diagnosis and crashes the program.
The best way to find out more about the problem is to run the program
under the
[race detector](/blog/race-detector),
which will more reliably identify the race
and give more detail.

### MemStats Documentation

The [`runtime.MemStats`](/pkg/runtime/#MemStats)
type has been more thoroughly documented.

---
Source: The Go project, https://go.dev/doc/go1.8. Licence: BSD 3-Clause, text CC BY 4.0.
