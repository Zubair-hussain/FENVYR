# C API extension support for free threading: Identifying the Free-Threaded Build in C

The CPython C API exposes the `Py_GIL_DISABLED` macro: in the free-threaded
build it's defined to `1`, and in the regular build it's not defined.
You can use it to enable code that only runs under the free-threaded build:

```python
#ifdef Py_GIL_DISABLED
/* code that only runs in the free-threaded build */
#endif
```

**Note:**

   On Windows, this macro is not defined automatically, but must be specified
   to the compiler when building. The `sysconfig.get_config_var` function
   can be used to determine whether the current running interpreter had the
   macro defined.

---
Source: Python documentation, https://docs.python.org/3/howto/free-threading-extensions.html. Licence: PSF License 2, examples 0BSD.
