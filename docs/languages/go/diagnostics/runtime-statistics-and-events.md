# Introduction: Runtime statistics and events

The runtime provides stats and reporting of internal events for
users to diagnose performance and utilization problems at the
runtime level.

Users can monitor these stats to better understand the overall
health and performance of Go programs.
Some frequently monitored stats and states:

- `runtime.ReadMemStats`
reports the metrics related to heap
allocation and garbage collection. Memory stats are useful for
monitoring how much memory resources a process is consuming,
whether the process can utilize memory well, and to catch
memory leaks.

- `debug.ReadGCStats`
reads statistics about garbage collection.
It is useful to see how much of the resources are spent on GC pauses.
It also reports a timeline of garbage collector pauses and pause time percentiles.

- `debug.Stack`
returns the current stack trace. Stack trace
is useful to see how many goroutines are currently running,
what they are doing, and whether they are blocked or not.

- `debug.WriteHeapDump`
suspends the execution of all goroutines
and allows you to dump the heap to a file. A heap dump is a
snapshot of a Go process' memory at a given time. It contains all
allocated objects as well as goroutines, finalizers, and more.

- `runtime.NumGoroutine`
returns the number of current goroutines.
The value can be monitored to see whether enough goroutines are
utilized, or to detect goroutine leaks.

### Execution tracer

Go comes with a runtime execution tracer to capture a wide range
of runtime events. Scheduling, syscall, garbage collections,
heap size, and other events are collected by runtime and available
for visualization by the go tool trace. Execution tracer is a tool
to detect latency and utilization problems. You can examine how well
the CPU is utilized, and when networking or syscalls are a cause of
preemption for the goroutines.

Tracer is useful to:

- Understand how your goroutines execute.

- Understand some of the core runtime events such as GC runs.

- Identify poorly parallelized execution.

However, it is not great for identifying hot spots such as
analyzing the cause of excessive memory or CPU usage.
Use profiling tools instead first to address them.

Above, the go tool trace visualization shows the execution started
fine, and then it became serialized. It suggests that there might
be lock contention for a shared resource that creates a bottleneck.

See `go` `tool` `trace`
to collect and analyze runtime traces.

### GODEBUG

Runtime also emits events and information if
GODEBUG
environmental variable is set accordingly.

- GODEBUG=gctrace=1 prints garbage collector events at
each collection, summarizing the amount of memory collected
and the length of the pause.

- GODEBUG=inittrace=1 prints a summary of execution time and memory allocation
information for completed package initialization work.

- GODEBUG=schedtrace=X prints scheduling events every X milliseconds.

The GODEBUG environmental variable can be used to disable use of
instruction set extensions in the standard library and runtime.

- GODEBUG=cpu.all=off disables the use of all optional
instruction set extensions.

- GODEBUG=cpu.extension=off disables use of instructions from the
specified instruction set extension.
extension is the lower case name for the instruction set extension
such as sse41 or avx.

---
Source: The Go project, https://go.dev/doc/diagnostics. Licence: BSD 3-Clause, text CC BY 4.0.
