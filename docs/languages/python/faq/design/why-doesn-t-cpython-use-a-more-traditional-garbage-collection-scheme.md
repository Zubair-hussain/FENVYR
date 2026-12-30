# Design and History FAQ: Why doesn't CPython use a more traditional garbage collection scheme?

For one thing, this is not a C standard feature and hence it's not portable.
(Yes, we know about the Boehm GC library.  It has bits of assembler code for
*most* common platforms, not for all of them, and although it is mostly
transparent, it isn't completely transparent; patches are required to get
Python to work with it.)

Traditional GC also becomes a problem when Python is embedded into other
applications.  While in a standalone Python it's fine to replace the standard
`malloc()` and `free()` with versions provided by the GC library, an application
embedding Python may want to have its *own* substitute for `malloc()` and `free()`,
and may not want Python's.  Right now, CPython works with anything that
implements `malloc()` and `free()` properly.

---
Source: Python documentation, https://docs.python.org/3/faq/design.html. Licence: PSF License 2, examples 0BSD.
