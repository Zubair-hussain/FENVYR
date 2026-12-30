# Type Object Structures: Heap Types

An alternative to `static types` is *heap-allocated types*,
or *heap types* for short, which correspond closely to classes created by
Python's `class` statement. Heap types have the `Py_TPFLAGS_HEAPTYPE`
flag set.

This is done by filling a `PyType_Spec` structure and calling
`PyType_FromSpec`, `PyType_FromSpecWithBases`,
`PyType_FromModuleAndSpec`, or `PyType_FromMetaclass`.

---
Source: Python documentation, https://docs.python.org/3/c-api/typeobj.html. Licence: PSF License 2, examples 0BSD.
