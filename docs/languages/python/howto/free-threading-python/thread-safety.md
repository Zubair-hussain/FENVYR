# Python support for free threading: Thread safety

The free-threaded build of CPython aims to provide similar thread-safety
behavior at the Python level to the default GIL-enabled build.  Built-in
types like `dict`, `list`, and `set` use internal locks
to protect against concurrent modifications in ways that behave similarly to
the GIL.  See `threadsafety` for the guarantees provided by built-in types.

**Note:**

   It's recommended to use the `threading.Lock` or other synchronization
   primitives instead of relying on the internal locks of built-in types, when
   possible.

---
Source: Python documentation, https://docs.python.org/3/howto/free-threading-python.html. Licence: PSF License 2, examples 0BSD.
