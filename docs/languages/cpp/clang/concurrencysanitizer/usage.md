# ConcurrencySanitizer: Usage

Compile and link the complete program with `-fsanitize=concurrency`. Use `-g`
to include source locations in reports and `-O1` or higher for representative
optimized code.

For a CPU program:

```console
$ clang++ -fsanitize=concurrency -g -O1 race.cpp -pthread
$ ./a.out
```

For a HIP program:

```console
$ clang++ -x hip --offload-arch=gfx1030 -fsanitize=concurrency \
    -g -O1 race.hip
$ ./a.out
```

For an OpenMP offload program:

```console
$ clang++ -fopenmp --offload-arch=gfx1030 -fsanitize=concurrency \
    -g -O1 race.cpp
$ ./a.out
```

When CSan detects a race, it writes a report to standard error. A watchpoint
report normally identifies both conflicting accesses:

```text
WARNING: ConcurrencySanitizer: data race
  Write of size 4 at 0x...:
    #0 update race.cpp:12
  Previous write of size 4 at 0x...:
    #0 update race.cpp:13
```

A value change without a matching instrumented access is reported as a
`data race of unknown origin` and contains only the sampled access. GPU reports
also identify the block, thread, and lane and may name the global variable
containing the raced address.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ConcurrencySanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
