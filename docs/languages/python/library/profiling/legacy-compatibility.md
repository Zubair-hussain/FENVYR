# profiling --- Python profilers: Legacy compatibility

For backward compatibility, the `cProfile` module remains available as an
alias to `profiling.tracing`. Existing code using `import cProfile` will
continue to work without modification in all future Python versions.

Deprecated since version 3.15

   The pure Python `profile` module is deprecated and will be removed in
   Python 3.17. Use `profiling.tracing` (or its alias `cProfile`)
   instead. See `profile` for migration guidance.

**See also:**

   `profiling.sampling`
      Statistical sampling profiler with flame graphs, heatmaps, and GIL analysis.
      Recommended for most users.

   `profiling.tracing`
      Deterministic tracing profiler for exact call counts.

   `pstats`
      Statistics analysis and formatting for profile data.

   `timeit`
      Module for measuring execution time of small code snippets.

---
Source: Python documentation, https://docs.python.org/3/library/profiling.html. Licence: PSF License 2, examples 0BSD.
