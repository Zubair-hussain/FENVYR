# Type Object Structures: Static Types

Traditionally, types defined in C code are *static*, that is,
a static `PyTypeObject` structure is defined directly in code
and initialized using `PyType_Ready`.

This results in types that are limited relative to types defined in Python:

* Static types are limited to one base, i.e. they cannot use multiple
  inheritance.
* Static type objects (but not necessarily their instances) are immutable.
  It is not possible to add or modify the type object's attributes from Python.
* Static type objects are shared across
  `sub-interpreters`, so they should not
  include any subinterpreter-specific state.

Also, since `PyTypeObject` is only part of the `Limited API` as an opaque struct, any extension modules using static types must be
compiled for a specific Python minor version.

---
Source: Python documentation, https://docs.python.org/3/c-api/typeobj.html. Licence: PSF License 2, examples 0BSD.
