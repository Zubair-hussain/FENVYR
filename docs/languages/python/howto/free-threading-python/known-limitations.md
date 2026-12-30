# Python support for free threading: Known limitations

This section describes known limitations of the free-threaded CPython build.

### Immortalization

In the free-threaded build, some objects are `immortal`.
Immortal objects are not deallocated and have reference counts that are
never modified.  This is done to avoid reference count contention that would
prevent efficient multi-threaded scaling.

As of the 3.14 release, immortalization is limited to:

* Code constants: numeric literals, string literals, and tuple literals
  composed of other constants.
* Strings interned by `sys.intern`.

### Frame objects

It is not safe to access `frame.f_locals` from a `frame`
object if that frame is currently executing in another thread, and doing so may
crash the interpreter.

### Iterators

It is generally not thread-safe to access the same iterator object from
multiple threads concurrently, and threads may see duplicate or missing
elements.

### Single-threaded performance

The free-threaded build has additional overhead when executing Python code
compared to the default GIL-enabled build.  The amount of overhead depends
on the workload and hardware.  On the pyperformance benchmark suite, the
average overhead ranges from about 1% on macOS aarch64 to 8% on x86-64 Linux
systems.

---
Source: Python documentation, https://docs.python.org/3/howto/free-threading-python.html. Licence: PSF License 2, examples 0BSD.
