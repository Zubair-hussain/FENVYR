# Dictionary objects: Frozen dictionary objects

New in version 3.15

**`PyTypeObject PyFrozenDict_Type`**

   This instance of `PyTypeObject` represents the Python frozen
   dictionary type.
   This is the same object as `frozendict` in the Python layer.

**`int PyAnyDict_Check(PyObject *p)`**

   Return true if *p* is a `dict` object, a `frozendict` object,
   or an instance of a subtype of the `dict` or `frozendict`
   type.
   This function always succeeds.

**`int PyAnyDict_CheckExact(PyObject *p)`**

   Return true if *p* is a `dict` object or a `frozendict` object,
   but not an instance of a subtype of the `dict` or
   `frozendict` type.
   This function always succeeds.

**`int PyFrozenDict_Check(PyObject *p)`**

   Return true if *p* is a `frozendict` object or an instance of a
   subtype of the `frozendict` type.
   This function always succeeds.

**`int PyFrozenDict_CheckExact(PyObject *p)`**

   Return true if *p* is a `frozendict` object, but not an instance of a
   subtype of the `frozendict` type.
   This function always succeeds.

**`PyObject* PyFrozenDict_New(PyObject *iterable)`**

   Return a new `frozendict` from an iterable, or `NULL` on failure
   with an exception set.

   Create an empty dictionary if *iterable* is `NULL`.

---
Source: Python documentation, https://docs.python.org/3/c-api/dict.html. Licence: PSF License 2, examples 0BSD.
