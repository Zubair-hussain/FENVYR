# Python support for free threading

Starting with the 3.13 release, CPython has support for a build of
Python called `free threading` where the `global interpreter lock`
(GIL) is disabled.  Free-threaded execution allows for full utilization of the
available processing power by running threads in parallel on available CPU cores.
While not all software will benefit from this automatically, programs
designed with threading in mind will run faster on multi-core hardware.

Some third-party packages, in particular ones
with an `extension module`, may not be ready for use in a
free-threaded build, and will re-enable the `GIL`.

This document describes the implications of free threading
for Python code.  See `freethreading-extensions-howto` for information on
how to write C extensions that support the free-threaded build.

**See also:**

   `703` – Making the Global Interpreter Lock Optional in CPython for an
   overall description of free-threaded Python.

---
Source: Python documentation, https://docs.python.org/3/howto/free-threading-python.html. Licence: PSF License 2, examples 0BSD.
