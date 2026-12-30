# Performance Investigation: Performance analysis using uftrace

[uftrace](https://github.com/namhyung/uftrace/wiki/Tutorial#getting-started) is a great tool to generate rich profile data
that you can use to focus and drill down into the timeline of your application.
We will use it to generate Chromium trace JSON.
In contrast to `perf`, this approach statically instruments every function, so it should be more precise and thorough than the sampling-based approaches like `perf`.
In contrast to using `-ftime-trace`, functions don't need to opt-in to be profiled using `llvm::TimeTraceScope`.
All functions are profiled due to automatic static instrumentation.

There is only one prerequisite to use this tool.
You need to build the binary you are about to instrument using `-pg` or `-finstrument-functions`.
This will make it run substantially slower but allows rich instrumentation.
It will also consume many gigabites of storage for a single trace unless filter flags are used during recording.

```bash
uftrace record  clang -cc1 -analyze -verify clang/test/Analysis/string.c \
      -analyzer-checker=core,unix,alpha.unix.cstring,debug.ExprInspection
uftrace dump --filter=".*::AnalysisConsumer::HandleTranslationUnit" --time-filter=300 --chrome > trace.json
```

In this picture, you can see the functions below the Static Analyzer's entry point, which takes at least 300 nanoseconds to run, visualized by Chrome's `about:tracing` page
You can also see how deep function calls we may have due to AST visitors.

Using different filters can reduce the number of functions to record.
For the common options, refer to the `uftrace` [documentation](https://github.com/namhyung/uftrace/blob/master/doc/uftrace-record.md#common-options).

Similar filters can be applied for dumping too. That way you can reuse the same (detailed)
recording to selectively focus on some special part using a refinement of the filter flags.
Remember, the trace JSON needs to fit into Chrome's `about:tracing` or [speedscope](https://speedscope.app),
thus it needs to be of a limited size.
If you do not apply filters on recording, you will collect a large trace and every dump operation
would need to sieve through the much larger recording which may be annoying if done repeatedly.

If the trace JSON is still too large to load, have a look at the dump as plain text and look for frequent entries that refer to non-interesting parts.
Once you have some of those, add them as `--hide` flags to the `uftrace dump` call.
To see what functions appear frequently in the trace, use this command:

```bash
cat trace.json | grep -Po '"name":"(.+)"' | sort | uniq -c | sort -nr | head -n 50
```

`uftrace` can also dump the report as a Flame graph using `uftrace dump --flame-graph`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/developer-docs/PerformanceInvestigation.html. Licence: Apache-2.0 with LLVM exceptions.
