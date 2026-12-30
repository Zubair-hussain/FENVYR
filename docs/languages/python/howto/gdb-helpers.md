# Debugging C API extensions and CPython internals with GDB

This document explains how the Python GDB extension, `python-gdb.py`, can
be used with the GDB debugger to debug CPython extensions and the
CPython interpreter itself.

When debugging low-level problems such as crashes or deadlocks, a low-level
debugger, such as GDB, is useful to diagnose and correct the issue.
By default, GDB (or any of its front-ends) doesn't support high-level
information specific to the CPython interpreter.

The `python-gdb.py` extension adds CPython interpreter information to GDB.
The extension helps introspect the stack of currently executing Python functions.
Given a Python object represented by a `PyObject *` pointer,
the extension surfaces the type and value of the object.

Developers who are working on CPython extensions or tinkering with parts
of CPython that are written in C can use this document to learn how to use the
`python-gdb.py` extension with GDB.

**Note:**

   This document assumes that you are familiar with the basics of GDB and the
   CPython C API. It consolidates guidance from the
   [devguide](https://devguide.python.org)  and the
   [Python wiki](https://wiki.python.org/moin/DebuggingWithGdb).

---
Source: Python documentation, https://docs.python.org/3/howto/gdb_helpers.html. Licence: PSF License 2, examples 0BSD.
