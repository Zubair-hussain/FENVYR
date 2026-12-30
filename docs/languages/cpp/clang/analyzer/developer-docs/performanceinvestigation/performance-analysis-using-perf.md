# Performance Investigation: Performance analysis using perf

[Perf](https://perfwiki.github.io/main/) is a tool for conducting sampling-based profiling.
It's easy to start profiling, you only have 2 prerequisites.
Build with `-fno-omit-frame-pointer` and debug info (`-g`).
You can use release builds, but probably the easiest is to set the `CMAKE_BUILD_TYPE=RelWithDebInfo`
along with `CMAKE_CXX_FLAGS="-fno-omit-frame-pointer"` when configuring `llvm`.
Here is how to [get started](https://llvm.org/docs/CMake.html#quick-start) if you are in trouble.

```bash
:  execution.

# -F: Sampling frequency, use `-F max` for maximal frequency
# -g: Enable call-graph recording for both kernel and user space
perf record -F 99 -g --  clang -cc1 -analyze -verify clang/test/Analysis/string.c \
      -analyzer-checker=core,unix,alpha.unix.cstring,debug.ExprInspection
```

Once you have the profile data, you can use it to produce a Flame graph.
A Flame graph is a visual representation of the stack frames of the samples.
Common stack frame prefixes are squashed together, making up a wider bar.
The wider the bar, the more time was spent under that particular stack frame,
giving a sense of how the overall execution time was spent.

Clone the [FlameGraph](https://github.com/brendangregg/FlameGraph) git repository,
as we will use some scripts from there to convert the `perf` samples into a Flame graph.
It's also useful to check out Brendan Gregg's (the author of FlameGraph)
[homepage](https://www.brendangregg.com/FlameGraphs/cpuflamegraphs.html).

```bash
perf script | /path/to/FlameGraph/stackcollapse-perf.pl > perf.folded
/path/to/FlameGraph/flamegraph.pl perf.folded  > perf.svg
firefox perf.svg
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/developer-docs/PerformanceInvestigation.html. Licence: Apache-2.0 with LLVM exceptions.
