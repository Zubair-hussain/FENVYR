# profile --- Pure Python profiler

**`profile`**

**Source code:** `Lib/profile.py`

--------------

The `profile` module is deprecated and will be removed in Python 3.17.
Use `profiling.tracing` instead.

The `profile` module provides a pure Python implementation of a
deterministic profiler. While useful for understanding profiler internals or
extending profiler behavior through subclassing, its pure Python implementation
introduces significant overhead compared to the C-based `profiling.tracing`
module.

For most profiling tasks, use:

- `profiling.sampling` for production debugging with zero overhead
- `profiling.tracing` for development and testing

---
Source: Python documentation, https://docs.python.org/3/library/profile.html. Licence: PSF License 2, examples 0BSD.
