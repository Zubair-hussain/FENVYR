# Python support for the perf map compatible profilers: How to obtain the best results

For best results, keep frame pointers enabled. On supported GCC-compatible
toolchains, CPython builds itself with `-fno-omit-frame-pointer` and similar
flags (see `--without-frame-pointers` for details). These flags allow
profilers to unwind using only the frame pointer and not on DWARF debug
information. This is because as the code that is interposed to allow `perf`
support is dynamically generated it doesn't have any DWARF debugging information
available.

You can check if your system has been compiled with this flag by running:

```python
$ python -m sysconfig | grep 'no-omit-frame-pointer'
```

If you don't see any output it means that your interpreter has not been compiled with
frame pointers and therefore it may not be able to show Python functions in the output
of `perf`.

---
Source: Python documentation, https://docs.python.org/3/howto/perf_profiling.html. Licence: PSF License 2, examples 0BSD.
