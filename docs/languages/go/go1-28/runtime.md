# DRAFT RELEASE NOTES: Runtime

### Process memory profile

A new profile type that breaks down the process's memory usage into Go and
non-Go memory is now available.
It can be accessed as `procmem` via [`runtime/pprof.Lookup`](/pkg/runtime/pprof#Lookup)
and [`net/http/pprof`](/pkg/net/http/pprof).

Go developers are often confused when the heap profile shows less than half of
a process's resident set size (RSS).
That's because it only accounts for live heap objects, leaving out dead objects
(often around half the heap under default GC settings) and other Go and non-Go
memory.

The `procmem` profile closes this gap.
Go memory is taken from [`runtime/metrics`](/pkg/runtime/metrics) and split
into the heap, stacks, and runtime metadata. The heap includes sampled live and
dead objects from the most recent GC cycle.
Non-Go memory, such as C allocations, is estimated from OS memory statistics
(currently RSS on Linux and Darwin), so the profile typically totals RSS. On
Linux, it is further split into file-backed/shared and anonymous memory.

Since `procmem` is a superset of the `inuse_space` heap profile, it should be
preferred for most uses.

The runtime work supporting `procmem` can be disabled with
`GODEBUG=procmemprofile=0`. If you encounter a need to set this `GODEBUG`, please [file an issue](/issue/new).

Special thanks to Felix Geisendörfer and Nick Ripley at Datadog for
contributing this work.

---
Source: The Go project, https://go.dev/doc/go1.28. Licence: BSD 3-Clause, text CC BY 4.0.
