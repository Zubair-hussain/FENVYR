# profile --- Pure Python profiler: Migration

Migrating from `profile` to `profiling.tracing` is straightforward.
The APIs are compatible:

```python
# Old (deprecated)
import profile
profile.run('my_function()')

# New (recommended)
import profiling.tracing
profiling.tracing.run('my_function()')
```

For most code, replacing `import profile` with `import profiling.tracing`
(and using `profiling.tracing` instead of `profile` throughout) provides
a straightforward migration path.

**Note:**

   The `cProfile` module remains available as a backward-compatible alias
   to `profiling.tracing`. Existing code using `import cProfile` will
   continue to work without modification.

---
Source: Python documentation, https://docs.python.org/3/library/profile.html. Licence: PSF License 2, examples 0BSD.
