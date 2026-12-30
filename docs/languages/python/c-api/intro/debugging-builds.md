# Introduction: Debugging Builds

Python can be built with several macros to enable extra checks of the
interpreter and extension modules.  These checks tend to add a large amount of
overhead to the runtime so they are not enabled by default.

A full list of the various types of debugging builds is in the file
`Misc/SpecialBuilds.txt` in the Python source distribution. Builds are
available that support tracing of reference counts, debugging the memory
allocator, or low-level profiling of the main interpreter loop.  Only the most
frequently used builds will be described in the remainder of this section.

**`Py_DEBUG`**

Compiling the interpreter with the `Py_DEBUG` macro defined produces
what is generally meant by `a debug build of Python`.

On Unix, `Py_DEBUG` can be enabled by adding `--with-pydebug`
to the `./configure` command. This will also disable compiler optimization.

On Windows, selecting a debug build (e.g., by passing the `-d` option to
`Platforms/Windows/build.bat`) automatically enables `Py_DEBUG`.
Additionally, the presence of the not-Python-specific `_DEBUG` macro,
when defined by the compiler, will also implicitly enable `Py_DEBUG`.

In addition to the reference count debugging described below, extra checks are
performed. See `Python Debug Build` for more details.

Defining `Py_TRACE_REFS` enables reference tracing
(see the `configure --with-trace-refs option`).
When defined, a circular doubly linked list of active objects is maintained by adding two extra
fields to every `PyObject`.  Total allocations are tracked as well.  Upon
exit, all existing references are printed.  (In interactive mode this happens
after every statement run by the interpreter.)

Please refer to `Misc/SpecialBuilds.txt` in the Python source distribution
for more detailed information.

---
Source: Python documentation, https://docs.python.org/3/c-api/intro.html. Licence: PSF License 2, examples 0BSD.
