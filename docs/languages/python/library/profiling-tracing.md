# profiling.tracing --- Deterministic profiler

**`profiling.tracing`**

**`cProfile`**

New in version 3.15

**Source code:** `Lib/profiling/tracing/`

--------------

The `profiling.tracing` module provides deterministic profiling of Python
programs. It monitors every function call, function return, and exception event,
recording precise timing for each. This approach provides exact call counts and
complete visibility into program execution, making it ideal for development and
testing scenarios.

**Note:**

   This module is also available as `cProfile` for backward compatibility.
   The `cProfile` name will continue to work in all future Python versions.
   Use whichever import style suits your codebase:

```python
# Preferred (new style)
import profiling.tracing
profiling.tracing.run('my_function()')

# Also works (backward compatible)
import cProfile
cProfile.run('my_function()')
```

---
Source: Python documentation, https://docs.python.org/3/library/profiling.tracing.html. Licence: PSF License 2, examples 0BSD.
