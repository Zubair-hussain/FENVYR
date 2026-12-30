# profile --- Pure Python profiler: Differences from profiling.tracing

The `profile` module differs from `profiling.tracing` in several
ways:

**Higher overhead.** The pure Python implementation is significantly slower
than the C implementation, making it unsuitable for profiling long-running
programs or performance-sensitive code.

**Calibration support.** The `profile` module supports calibration to
compensate for profiling overhead. This is not needed in `profiling.tracing`
because the C implementation has negligible overhead.

**Custom timers.** Both modules support custom timers, but `profile`
accepts timer functions that return tuples (like `os.times`), while
`profiling.tracing` requires a function returning a single number.

**Subclassing.** The pure Python implementation is easier to subclass and
extend for custom profiling behavior.

---
Source: Python documentation, https://docs.python.org/3/library/profile.html. Licence: PSF License 2, examples 0BSD.
