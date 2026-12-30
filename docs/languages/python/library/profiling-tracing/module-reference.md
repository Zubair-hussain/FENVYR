# profiling.tracing --- Deterministic profiler: Module reference

**`run(command, filename=None, sort=-1)`**

   Profile execution of a command and print or save the results.

   This function executes the *command* string using `exec` in the
   `__main__` module's namespace:

```python
exec(command, __main__.__dict__, __main__.__dict__)
```

   If *filename* is not provided, the function creates a `pstats.Stats`
   instance and prints a summary to standard output. If *filename* is
   provided, the raw profile data is saved to that file for later analysis
   with `pstats`.

   The *sort* argument specifies the sort order for printed output, accepting
   any value recognized by `pstats.Stats.sort_stats`.

**`runctx(command, globals, locals, filename=None, sort=-1)`**

   Profile execution of a command with explicit namespaces.

   Like `run`, but executes the command with the specified *globals*
   and *locals* mappings instead of using the `__main__` module's namespace:

```python
exec(command, globals, locals)
```

**`Profile(timer=None, timeunit=0.0, subcalls=True, builtins=True)`**

   A profiler object that collects execution statistics.

   The optional *timer* argument specifies a custom timing function. If not
   provided, the profiler uses a platform-appropriate default timer. When
   supplying a custom timer, it must return a single number representing the
   current time. If the timer returns integers, use *timeunit* to specify the
   duration of one time unit (for example, `0.001` for milliseconds).

   The *subcalls* argument controls whether the profiler tracks call
   relationships between functions. The *builtins* argument controls whether
   built-in functions are profiled.

   Changed in version 3.8
      Added context manager support.

   **`enable()`**

      Start collecting profiling data.

   **`disable()`**

      Stop collecting profiling data.

   **`create_stats()`**

      Stop collecting data and record the results internally as the current
      profile.

   **`print_stats(sort=-1)`**

      Create a `pstats.Stats` object from the current profile and print
      the results to standard output.

      The *sort* argument specifies the sorting order. It accepts a single
      key or a tuple of keys for multi-level sorting, using the same values
      as `pstats.Stats.sort_stats`.

      New in version 3.13
         Support for a tuple of sort keys.

   **`dump_stats(filename)`**

      Write the current profile data to *filename*. The file can be read by
      `pstats.Stats` for later analysis.

   **`run(cmd)`**

      Profile the command string via `exec`.

   **`runctx(cmd, globals, locals)`**

      Profile the command string via `exec` with the specified
      namespaces.

   **`runcall(func, /, *args, **kwargs)`**

      Profile a function call. Returns whatever *func* returns:

```python
result = pr.runcall(my_function, arg1, arg2, keyword=value)
```

**Note:**

   Profiling requires that the profiled code returns normally. If the
   interpreter terminates (for example, via `sys.exit`) during
   profiling, no results will be available.

---
Source: Python documentation, https://docs.python.org/3/library/profiling.tracing.html. Licence: PSF License 2, examples 0BSD.
