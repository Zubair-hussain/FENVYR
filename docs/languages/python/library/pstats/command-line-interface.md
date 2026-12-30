# pstats --- Statistics for profilers: Command-line interface

The `pstats` module can be invoked as a script to interactively browse
profile data:

```python
python -m pstats profile_output.prof
```

This opens a line-oriented interface (built on `cmd`) for examining the
statistics. Type `help` at the prompt for available commands.

**See also:**

   `profiling`
      Overview of Python profiling tools.

   `profiling.tracing`
      Deterministic tracing profiler.

   `profiling.sampling`
      Statistical sampling profiler.

---
Source: Python documentation, https://docs.python.org/3/library/pstats.html. Licence: PSF License 2, examples 0BSD.
