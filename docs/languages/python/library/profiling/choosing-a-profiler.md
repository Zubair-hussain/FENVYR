# profiling --- Python profilers: Choosing a profiler

For most performance analysis, use the statistical profiler
(`profiling.sampling`). It has minimal overhead, works for both development
and production, and provides rich visualization options including flame graphs,
heatmaps, GIL analysis, and more.

Use the deterministic profiler (`profiling.tracing`) when you need **exact
call counts** and cannot afford to miss any function calls. Since it instruments
every function call and return, it will capture even very fast functions that
complete between sampling intervals. The tradeoff is higher overhead.

The following table summarizes the key differences:

+--------------------+------------------------------+------------------------------+
| Feature            | Statistical sampling         | Deterministic                |
|                    | (`profiling.sampling`)  | (`profiling.tracing`)   |
+====================+==============================+==============================+
| **Overhead**       | Virtually none               | Moderate                     |
+--------------------+------------------------------+------------------------------+
| **Accuracy**       | Statistical estimate         | Exact call counts            |
+--------------------+------------------------------+------------------------------+
| **Output formats** | pstats, flame graph, heatmap,| pstats                       |
|                    | gecko, collapsed             |                              |
+--------------------+------------------------------+------------------------------+
| **Profiling modes**| Wall-clock, CPU, GIL         | Wall-clock                   |
+--------------------+------------------------------+------------------------------+
| **Special frames** | GC, native (C extensions)    | N/A                          |
+--------------------+------------------------------+------------------------------+
| **Attach to PID**  | Yes                          | No                           |
+--------------------+------------------------------+------------------------------+

### When to use statistical sampling

The statistical profiler (`profiling.sampling`) is recommended for most
performance analysis tasks. Use it the same way you would use
`profiling.tracing`:

```python
python -m profiling.sampling run script.py
```

One of the main strengths of the sampling profiler is its variety of output
formats. Beyond traditional pstats tables, it can generate interactive
flame graphs that visualize call hierarchies, line-level source heatmaps that
show exactly where time is spent in your code, and Firefox Profiler output for
timeline-based analysis.

The profiler also provides insight into Python interpreter behavior that
deterministic profiling cannot capture. Use `--mode gil` to identify GIL
contention in multi-threaded code, `--mode cpu` to measure actual CPU time
excluding I/O waits, or inspect `<GC>` frames to understand garbage collection
overhead. The `--native` option reveals time spent in C extensions, helping
distinguish Python overhead from library performance.

For multi-threaded applications, the `-a` option samples all threads
simultaneously, showing how work is distributed. And for production debugging,
the `attach` command connects to any running Python process by PID without
requiring a restart or code changes.

### When to use deterministic tracing

The deterministic profiler (`profiling.tracing`) instruments every function
call and return. This approach has higher overhead than sampling, but guarantees
complete coverage of program execution.

The primary reason to choose deterministic tracing is when you need exact call
counts. Statistical profiling estimates frequency based on sampling, which may
undercount short-lived functions that complete between samples. If you need to
verify that an optimization actually reduced the number of function calls, or
if you want to trace the complete call graph to understand caller-callee
relationships, deterministic tracing is the right choice.

Deterministic tracing also excels at capturing functions that execute in
microseconds. Such functions may not appear frequently enough in statistical
samples, but deterministic tracing records every invocation regardless of
duration.

---
Source: Python documentation, https://docs.python.org/3/library/profiling.html. Licence: PSF License 2, examples 0BSD.
