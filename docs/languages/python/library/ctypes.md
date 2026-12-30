# ctypes --- A foreign function library for Python

**`ctypes`**

**Source code:** `Lib/ctypes`

--------------

`ctypes` is a foreign function library for Python.  It provides C compatible
data types, and allows calling functions in DLLs or shared libraries.  It can be
used to wrap these libraries in pure Python.

**Warning:**

   `ctypes` provides low-level access to native libraries and the
   process's memory, bypassing Python's safety mechanisms and allowing
   execution of arbitrary native code.
   Incorrect use can corrupt data and objects, reveal sensitive information,
   cause crashes, or otherwise compromise the running process.

---
Source: Python documentation, https://docs.python.org/3/library/ctypes.html. Licence: PSF License 2, examples 0BSD.
