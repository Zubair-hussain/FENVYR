# faulthandler --- Dump the Python traceback

**`faulthandler`**

New in version 3.3

----------------

This module contains functions to dump Python tracebacks explicitly, on a fault,
after a timeout, or on a user signal. Call `faulthandler.enable` to
install fault handlers for the `signal.SIGSEGV`,
`signal.SIGFPE`, `signal.SIGABRT`, `signal.SIGBUS`, and
`signal.SIGILL` signals. You can also
enable them at startup by setting the `PYTHONFAULTHANDLER` environment
variable or by using the `-X` `faulthandler` command line option.

The fault handler is compatible with system fault handlers like Apport or the
Windows fault handler. The module uses an alternative stack for signal handlers
if the `sigaltstack` function is available. This allows it to dump the
traceback even on a stack overflow.

The fault handler is called on catastrophic cases and therefore can only use
signal-safe functions (e.g. it cannot allocate memory on the heap). Because of
this limitation traceback dumping is minimal compared to normal Python
tracebacks:

* Only ASCII is supported. The `backslashreplace` error handler is used on
  encoding.
* Each string is limited to 500 characters.
* Only the filename, the function name and the line number are
  displayed. (no source code)
* It is limited to 100 frames per thread, and 100 threads
  (configurable via *max_threads*).
* The order is reversed: the most recent call is shown first.

By default, the Python traceback is written to `sys.stderr`. To see
tracebacks, applications must be run in the terminal. A log file can
alternatively be passed to `faulthandler.enable`.

The module is implemented in C, so tracebacks can be dumped on a crash or when
Python is deadlocked.

The `Python Development Mode` calls `faulthandler.enable`
at Python startup.

**See also:**

   Module `pdb`
      Interactive source code debugger for Python programs.

   Module `traceback`
      Standard interface to extract, format and print stack traces of Python programs.

---
Source: Python documentation, https://docs.python.org/3/library/faulthandler.html. Licence: PSF License 2, examples 0BSD.
