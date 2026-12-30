# Python Development Mode: Effects of the Python Development Mode

Enabling the Python Development Mode is similar to the following command, but
with additional effects described below:

```python
PYTHONMALLOC=debug PYTHONASYNCIODEBUG=1 python -W default -X faulthandler
```

Effects of the Python Development Mode:

* Add `default` `warning filter`. The
  following warnings are shown:

  * `DeprecationWarning`
  * `ImportWarning`
  * `PendingDeprecationWarning`
  * `ResourceWarning`

  Normally, the above warnings are filtered by the default `warning
  filters`.

  It behaves as if the `-W default` command line option is used.

  Use the `-W error` command line option or set the
  `PYTHONWARNINGS` environment variable to `error` to treat warnings
  as errors.

* Install debug hooks on memory allocators to check for:

  * Buffer underflow
  * Buffer overflow
  * Memory allocator API violation
  * Unsafe usage of the GIL

  See the `PyMem_SetupDebugHooks` C function.

  It behaves as if the `PYTHONMALLOC` environment variable is set to
  `debug`.

  To enable the Python Development Mode without installing debug hooks on
  memory allocators, set the `PYTHONMALLOC` environment variable to
  `default`.

* Call `faulthandler.enable` at Python startup to install handlers for
  the `signal.SIGSEGV`, `signal.SIGFPE`,
  `signal.SIGABRT`, `signal.SIGBUS` and
  `signal.SIGILL` signals to dump the Python traceback on a crash.

  It behaves as if the `-X faulthandler` command line option is
  used or if the `PYTHONFAULTHANDLER` environment variable is set to
  `1`.

* Enable `asyncio debug mode`. For example,
  `asyncio` checks for coroutines that were not awaited and logs them.

  It behaves as if the `PYTHONASYNCIODEBUG` environment variable is set
  to `1`.

* Check the *encoding* and *errors* arguments for string encoding and decoding
  operations. Examples: `open`, `str.encode` and
  `bytes.decode`.

  By default, for best performance, the *errors* argument is only checked at
  the first encoding/decoding error and the *encoding* argument is sometimes
  ignored for empty strings.

* The `io.IOBase` destructor logs `close()` exceptions.
* Set the `sys.flags.dev_mode` attribute of `sys.flags` to
  `True`.

The Python Development Mode does not enable the `tracemalloc` module by
default, because the overhead cost (to performance and memory) would be too
large. Enabling the `tracemalloc` module provides additional information
on the origin of some errors. For example, `ResourceWarning` logs the
traceback where the resource was allocated, and a buffer overflow error logs
the traceback where the memory block was allocated.

The Python Development Mode does not prevent the `-O` command line
option from removing `assert` statements nor from setting
`__debug__` to `False`.

The Python Development Mode can only be enabled at the Python startup. Its
value can be read from `sys.flags.dev_mode`.

Changed in version 3.8
   The `io.IOBase` destructor now logs `close()` exceptions.

Changed in version 3.9
   The *encoding* and *errors* arguments are now checked for string encoding
   and decoding operations.

---
Source: Python documentation, https://docs.python.org/3/library/devmode.html. Licence: PSF License 2, examples 0BSD.
