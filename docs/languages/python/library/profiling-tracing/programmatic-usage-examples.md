# profiling.tracing --- Deterministic profiler: Programmatic usage examples

For more control over profiling, use the module's functions and classes
directly.

### Basic profiling

The simplest approach uses the `run` function:

```python
import profiling.tracing
profiling.tracing.run('my_function()')
```

This profiles the given code string and prints a summary to standard output.
To save results for later analysis:

```python
profiling.tracing.run('my_function()', 'output.prof')
```

### Using the `Profile` class

The `Profile` class provides fine-grained control:

```python
import profiling.tracing
import pstats
from io import StringIO

pr = profiling.tracing.Profile()
pr.enable()
# ... code to profile ...
pr.disable()

# Print results
s = StringIO()
ps = pstats.Stats(pr, stream=s).sort_stats(pstats.SortKey.CUMULATIVE)
ps.print_stats()
print(s.getvalue())
```

The `Profile` class also works as a context manager:

```python
import profiling.tracing

with profiling.tracing.Profile() as pr:
    # ... code to profile ...

pr.print_stats()
```

---
Source: Python documentation, https://docs.python.org/3/library/profiling.tracing.html. Licence: PSF License 2, examples 0BSD.
