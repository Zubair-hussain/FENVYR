# profiling.tracing --- Deterministic profiler: Command-line interface

The `profiling.tracing` module can be invoked as a script to profile
another script or module:

```shell-session
python -m profiling.tracing [-o output_file] [-s sort_order] (-m module | script.py)
```

This runs the specified script or module under the profiler and prints the
results to standard output (or saves them to a file).

**`-o <output_file>`**

   Write the profile results to a file instead of standard output. The output
   file can be read by the `pstats` module for later analysis.

**`-s <sort_order>`**

   Sort the output by the specified key. This accepts any of the sort keys
   recognized by `pstats.Stats.sort_stats`, such as `cumulative`,
   `time`, `calls`, or `name`. This option only applies when

**`-m <module>`**

   Profile a module instead of a script. The module is located using the
   standard import mechanism.

   New in version 3.7
      The `-m` option for `cProfile`.

   New in version 3.8
      The `-m` option for `profile`.

---
Source: Python documentation, https://docs.python.org/3/library/profiling.tracing.html. Licence: PSF License 2, examples 0BSD.
