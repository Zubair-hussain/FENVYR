# profile --- Pure Python profiler: profile and profiling.tracing module reference

Both the `profile` and `profiling.tracing` modules provide the
following functions:

**`run(command, filename=None, sort=-1)`**

   This function takes a single argument that can be passed to the `exec`
   function, and an optional file name.  In all cases this routine executes:

```python
exec(command, __main__.__dict__, __main__.__dict__)
```

   and gathers profiling statistics from the execution. If no file name is
   present, then this function automatically creates a `pstats.Stats`
   instance and prints a simple profiling report. If the sort value is specified,
   it is passed to this `pstats.Stats` instance to control how the
   results are sorted.

**`runctx(command, globals, locals, filename=None, sort=-1)`**

   This function is similar to `run`, with added arguments to supply the
   globals and locals mappings for the *command* string. This routine
   executes:

```python
exec(command, globals, locals)
```

   and gathers profiling statistics as in the `run` function above.

**`Profile(timer=None, timeunit=0.0, subcalls=True, builtins=True)`**

   This class is normally only used if more precise control over profiling is
   needed than what the `profiling.tracing.run` function provides.

   A custom timer can be supplied for measuring how long code takes to run via
   the *timer* argument. This must be a function that returns a single number
   representing the current time. If the number is an integer, the *timeunit*
   specifies a multiplier that specifies the duration of each unit of time. For
   example, if the timer returns times measured in thousandths of seconds, the
   time unit would be `.001`.

   Directly using the `Profile` class allows formatting profile results
   without writing the profile data to a file:

```python
import profiling.tracing
import pstats
import io
from pstats import SortKey

pr = profiling.tracing.Profile()
pr.enable()
# ... do something ...
pr.disable()
s = io.StringIO()
sortby = SortKey.CUMULATIVE
ps = pstats.Stats(pr, stream=s).sort_stats(sortby)
ps.print_stats()
print(s.getvalue())
```

   The `Profile` class can also be used as a context manager (supported
   only in `profiling.tracing`, not in the deprecated `profile`
   module; see `typecontextmanager`):

```python
import profiling.tracing

with profiling.tracing.Profile() as pr:
    # ... do something ...

    pr.print_stats()
```

   Changed in version 3.8
      Added context manager support.

   **`enable()`**

      Start collecting profiling data. Only in `profiling.tracing`.

   **`disable()`**

      Stop collecting profiling data. Only in `profiling.tracing`.

   **`create_stats()`**

      Stop collecting profiling data and record the results internally
      as the current profile.

   **`print_stats(sort=-1)`**

      Create a `pstats.Stats` object based on the current
      profile and print the results to stdout.

      The *sort* parameter specifies the sorting order of the displayed
      statistics. It accepts a single key or a tuple of keys to enable
      multi-level sorting, as in `pstats.Stats.sort_stats`.

      New in version 3.13
         `Profile.print_stats` now accepts a tuple of keys.

   **`dump_stats(filename)`**

      Write the results of the current profile to *filename*.

   **`run(cmd)`**

      Profile the cmd via `exec`.

   **`runctx(cmd, globals, locals)`**

      Profile the cmd via `exec` with the specified global and
      local environment.

   **`runcall(func, /, *args, **kwargs)`**

      Profile `func(*args, **kwargs)`

Note that profiling will only work if the called command/function actually
returns.  If the interpreter is terminated (e.g. via a `sys.exit` call
during the called command/function execution) no profiling results will be
printed.

---
Source: Python documentation, https://docs.python.org/3/library/profile.html. Licence: PSF License 2, examples 0BSD.
