# profiling.tracing --- Deterministic profiler: Limitations

Deterministic profiling has inherent limitations related to timing accuracy.

The underlying timer typically has a resolution of about one millisecond.
Measurements cannot be more accurate than this resolution. With enough
measurements, timing errors tend to average out, but individual measurements
may be imprecise.

There is also latency between when an event occurs and when the profiler
captures the timestamp. Similarly, there is latency after reading the
timestamp before user code resumes. Functions called frequently accumulate
this latency, which can make them appear slower than they actually are. This
error is typically less than one clock tick per call but can become
significant for functions called many times.

The `profiling.tracing` module (and its `cProfile` alias) is
implemented as a C extension with low overhead, so these timing issues are
less pronounced than with the deprecated pure Python `profile` module.

**See also:**

   `profiling`
      Overview of Python profiling tools and guidance on choosing a profiler.

   `profiling.sampling`
      Statistical sampling profiler for production use.

   `pstats`
      Statistics analysis and formatting for profile data.

   `profile`
      Deprecated pure Python profiler (includes calibration documentation).

---
Source: Python documentation, https://docs.python.org/3/library/profiling.tracing.html. Licence: PSF License 2, examples 0BSD.
