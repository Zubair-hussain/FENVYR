# profiling --- Python profilers: Quick start

This section provides the minimal steps needed to start profiling. For complete
documentation, see the dedicated pages for each profiler.

### Statistical profiling

To profile a script, use the `profiling.sampling` module with the `run`
command:

```python
python -m profiling.sampling run script.py
python -m profiling.sampling run -m mypackage.module
```

This runs the script under the profiler and prints a summary of where time was
spent. For an interactive flame graph:

```python
python -m profiling.sampling run --flamegraph script.py
```

To profile an already-running process, use the `attach` command with the
process ID:

```python
python -m profiling.sampling attach 1234
```

For custom settings, specify the sampling interval (in microseconds) and
duration (in seconds):

```python
python -m profiling.sampling run -i 50 -d 30 script.py
```

### Deterministic profiling

To profile a script from the command line:

```python
python -m profiling.tracing script.py
```

To profile a piece of code programmatically:

```python
import profiling.tracing
profiling.tracing.run('my_function()')
```

This executes the given code under the profiler and prints a summary showing
exact function call counts and timing.

---
Source: Python documentation, https://docs.python.org/3/library/profiling.html. Licence: PSF License 2, examples 0BSD.
