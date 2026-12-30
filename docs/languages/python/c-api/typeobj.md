# Type Object Structures

Perhaps one of the most important structures of the Python object system is the
structure that defines a new type: the `PyTypeObject` structure.  Type
objects can be handled using any of the `PyObject_*` or
`PyType_*` functions, but do not offer much that's interesting to most
Python applications. These objects are fundamental to how objects behave, so
they are very important to the interpreter itself and to any extension module
that implements new types.

Type objects are fairly large compared to most of the standard types. The reason
for the size is that each type object stores a large number of values, mostly C
function pointers, each of which implements a small part of the type's
functionality.  The fields of the type object are examined in detail in this
section.  The fields will be described in the order in which they occur in the
structure.

In addition to the following quick reference, the `typedef-examples`
section provides at-a-glance insight into the meaning and use of
`PyTypeObject`.

---
Source: Python documentation, https://docs.python.org/3/c-api/typeobj.html. Licence: PSF License 2, examples 0BSD.
