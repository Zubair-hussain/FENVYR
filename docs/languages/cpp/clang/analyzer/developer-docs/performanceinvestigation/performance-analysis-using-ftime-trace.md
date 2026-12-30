# Performance Investigation: Performance analysis using -ftime-trace

You can add the `-ftime-trace=file.json` option to break down the analysis time into individual entry points and steps within each entry point.
You can explore the generated JSON file in a Chromium browser using the `chrome://tracing` URL,
or using [perfetto](https://ui.perfetto.dev) or [speedscope](https://speedscope.app).
Once you narrow down to specific analysis steps you are interested in, you can more effectively employ heavier profilers,
such as [Perf](https://perfwiki.github.io/main/) and [Callgrind](https://valgrind.org/docs/manual/cl-manual.html).

Each analysis step has a time scope in the trace, corresponds to processing of an exploded node, and is designated with a `ProgramPoint`.
If the `ProgramPoint` is associated with a location, you can see it on the scope metadata label.

Here is an example of a time trace produced with

```bash
clang -cc1 -analyze -verify clang/test/Analysis/string.c \
      -analyzer-checker=core,unix,alpha.unix.cstring,debug.ExprInspection \
      -ftime-trace=trace.json -ftime-trace-granularity=1
```

On the speedscope screenshot above, under the first time ruler is the bird's-eye view of the entire trace that spans a little over 60 milliseconds.
Under the second ruler (focused on the 18.09-18.13ms time point) you can see a narrowed-down portion.
The second box ("HandleCode memset...") that spans entire screen (and actually extends beyond it) corresponds to the analysis of `memset16_region_cast()` entry point that is defined in the "string.c" test file on line 1627.
Below it, you can find multiple sub-scopes each corresponding to processing of a single exploded node.

- First: a `PostStmt` for some statement on line 1634. This scope has a selected subscope "CheckerManager::runCheckersForCallEvent (Pre)" that takes 5 microseconds.
- Four other nodes, too small to be discernible at this zoom level
- Last on this screenshot: another `PostStmt` for a statement on line 1635.

In addition to the `-ftime-trace` option, you can use `-ftime-trace-granularity` to fine-tune the time trace.

- `-ftime-trace-granularity=NN` dumps only time scopes that are longer than NN microseconds.
- `-ftime-trace-verbose` enables some additional dumps in the frontend related to template instantiations.
  At the moment, it has no effect on the traces from the static analyzer.

Note: Both Chrome-tracing and speedscope tools might struggle with time traces above 100 MB in size.
Luckily, in most cases the default max-steps boundary of 225 000 produces the traces of approximately that size
for a single entry point.
You can use `-analyze-function=get_global_options` together with `-ftime-trace` to narrow down analysis to a specific entry point.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/developer-docs/PerformanceInvestigation.html. Licence: Apache-2.0 with LLVM exceptions.
