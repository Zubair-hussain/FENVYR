# Introduction to Go 1.9: Performance

As always, the changes are so general and varied that precise
statements about performance are difficult to make. Most programs
should run a bit faster, due to speedups in the garbage collector,
better generated code, and optimizations in the core library.

### Garbage Collector

Library functions that used to trigger stop-the-world garbage
collection now trigger concurrent garbage collection.
Specifically, [`runtime.GC`](/pkg/runtime/#GC),
[`debug.SetGCPercent`](/pkg/runtime/debug/#SetGCPercent),
and
[`debug.FreeOSMemory`](/pkg/runtime/debug/#FreeOSMemory),
now trigger concurrent garbage collection, blocking only the calling
goroutine until the garbage collection is done.

The
[`debug.SetGCPercent`](/pkg/runtime/debug/#SetGCPercent)
function only triggers a garbage collection if one is immediately
necessary because of the new GOGC value.
This makes it possible to adjust GOGC on-the-fly.

Large object allocation performance is significantly improved in
applications using large (>50GB) heaps containing many large
objects.

The [`runtime.ReadMemStats`](/pkg/runtime/#ReadMemStats)
function now takes less than 100µs even for very large heaps.

---
Source: The Go project, https://go.dev/doc/go1.9. Licence: BSD 3-Clause, text CC BY 4.0.
