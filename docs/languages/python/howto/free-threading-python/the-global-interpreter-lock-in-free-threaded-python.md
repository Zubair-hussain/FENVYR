# Python support for free threading: The global interpreter lock in free-threaded Python

Free-threaded builds of CPython support optionally running with the GIL enabled
at runtime using the environment variable `PYTHON_GIL` or
the command-line option `-X gil`.

The GIL may also automatically be enabled when importing a C-API extension
module that is not explicitly marked as supporting free threading.  A warning
will be printed in this case.

In addition to individual package documentation, the following websites track
the status of popular packages support for free threading:

* https://py-free-threading.github.io/tracking/
* https://hugovk.github.io/free-threaded-wheels/

---
Source: Python documentation, https://docs.python.org/3/howto/free-threading-python.html. Licence: PSF License 2, examples 0BSD.
