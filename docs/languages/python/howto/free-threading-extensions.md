# C API extension support for free threading

Starting with the 3.13 release, CPython has support for running with
the `global interpreter lock` (GIL) disabled in a configuration
called `free threading`.  This document describes how to adapt C API
extensions to support free threading.

---
Source: Python documentation, https://docs.python.org/3/howto/free-threading-extensions.html. Licence: PSF License 2, examples 0BSD.
