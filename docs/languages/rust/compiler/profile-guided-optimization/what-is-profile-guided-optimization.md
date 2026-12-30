# Profile-guided Optimization: What Is Profile-Guided Optimization?

The basic concept of PGO is to collect data about the typical execution of a
program (e.g. which branches it is likely to take) and then use this data to
inform optimizations such as inlining, machine-code layout, register allocation,
etc. Optimization levels `-Copt-level=2` and above are recommended for use of
profile guided optimization.

`rustc` supports profile guided optimization with two different kinds of
profiling. A sampling profiler can generate a profile with very low runtime
overhead, or you can build an instrumented version of the code that collects
more detailed profile information. Both kinds of profiles can provide execution
counts for instructions in the code and information on branches taken and
function invocation.

There are different ways of collecting data about a program's execution. One is
to run the program inside a profiler (such as `perf`) and another is to create
an instrumented binary, that is, a binary that has data collection built into
it, and run that.

---
Source: The rustc book, https://doc.rust-lang.org/rustc/profile-guided-optimization.html. Licence: MIT or Apache-2.0.
