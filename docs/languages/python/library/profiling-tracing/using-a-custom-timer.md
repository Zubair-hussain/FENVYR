# profiling.tracing --- Deterministic profiler: Using a custom timer

The `Profile` class accepts a custom timing function, allowing you to
measure different aspects of execution such as wall-clock time or CPU time.
Pass the timing function to the constructor:

```python
pr = profiling.tracing.Profile(my_timer_function)
```

The timer function must return a single number representing the current time.
If it returns integers, also specify *timeunit* to indicate the duration of
one unit:

```python
# Timer returns time in milliseconds
pr = profiling.tracing.Profile(my_ms_timer, 0.001)
```

For best performance, the timer function should be as fast as possible. The
profiler calls it frequently, so timer overhead directly affects profiling
overhead.

The `time` module provides several functions suitable for use as custom
timers:

- `time.perf_counter` for high-resolution wall-clock time
- `time.process_time` for CPU time (excluding sleep)
- `time.monotonic` for monotonic clock time

---
Source: Python documentation, https://docs.python.org/3/library/profiling.tracing.html. Licence: PSF License 2, examples 0BSD.
