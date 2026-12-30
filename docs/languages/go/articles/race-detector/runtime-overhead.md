# Introduction: Runtime Overhead

The cost of race detection varies by program, but for a typical program, memory
usage may increase by 5-10x and execution time by 2-20x.

The race detector currently allocates an extra 8 bytes per `defer`
and `recover` statement. Those extra allocations are not recovered until the goroutine
exits. This means that if you have a long-running goroutine that is
periodically issuing `defer` and `recover` calls,
the program memory usage may grow without bound. These memory allocations
will not show up in the output of `runtime.ReadMemStats` or
`runtime/pprof`.

---
Source: The Go project, https://go.dev/doc/articles/race_detector. Licence: BSD 3-Clause, text CC BY 4.0.
