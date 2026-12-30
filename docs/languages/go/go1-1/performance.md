# Introduction to Go 1.1: Performance

The performance of code compiled with the Go 1.1 gc tool suite should be noticeably
better for most Go programs.
Typical improvements relative to Go 1.0 seem to be about 30%-40%, sometimes
much more, but occasionally less or even non-existent.
There are too many small performance-driven tweaks through the tools and libraries
to list them all here, but the following major changes are worth noting:

  - The gc compilers generate better code in many cases, most noticeably for
    floating point on the 32-bit Intel architecture.
  - The gc compilers do more in-lining, including for some operations
    in the run-time such as [`append`](/pkg/builtin/#append)
    and interface conversions.
  - There is a new implementation of Go maps with significant reduction in
    memory footprint and CPU time.
  - The garbage collector has been made more parallel, which can reduce
    latencies for programs running on multiple CPUs.
  - The garbage collector is also more precise, which costs a small amount of
    CPU time but can reduce the size of the heap significantly, especially
    on 32-bit architectures.
  - Due to tighter coupling of the run-time and network libraries, fewer
    context switches are required on network operations.

---
Source: The Go project, https://go.dev/doc/go1.1. Licence: BSD 3-Clause, text CC BY 4.0.
