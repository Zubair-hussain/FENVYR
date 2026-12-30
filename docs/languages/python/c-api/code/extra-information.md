# Code Objects: Extra information

To support low-level extensions to frame evaluation, such as external
just-in-time compilers, it is possible to attach arbitrary extra data to
code objects.

These functions are part of the unstable C API tier:
this functionality is a CPython implementation detail, and the API
may change without deprecation warnings.

**`Py_ssize_t _PyEval_RequestCodeExtraIndex(freefunc free)`**

**`Py_ssize_t PyUnstable_Eval_RequestCodeExtraIndex(freefunc free)`**

   Return a new opaque index value used to adding data to code objects.

   You generally call this function once (per interpreter). Use the result with
   `PyUnstable_Code_GetExtra` and `PyUnstable_Code_SetExtra`
   to manipulate data on individual code objects.

   If *free* is not `NULL`: when a code object is deallocated,
   *free* will be called on non-`NULL` data stored under the new index.
   Use `Py_DecRef` when storing `PyObject`.

   New in version 3.6 as `_PyEval_RequestCodeExtraIndex`

   Changed in version 3.12

     Renamed to `PyUnstable_Eval_RequestCodeExtraIndex`.
     The old private name is deprecated, but will be available until the API
     changes.

**`int _PyCode_GetExtra(PyObject *code, Py_ssize_t index, void **extra)`**

**`int PyUnstable_Code_GetExtra(PyObject *code, Py_ssize_t index, void **extra)`**

   Set *extra* to the extra data stored under the given index.
   Return 0 on success. Set an exception and return -1 on failure.

   If no data was set under the index, set *extra* to `NULL` and return
   0 without setting an exception.

   New in version 3.6 as `_PyCode_GetExtra`

   Changed in version 3.12

     Renamed to `PyUnstable_Code_GetExtra`.
     The old private name is deprecated, but will be available until the API
     changes.

**`int _PyCode_SetExtra(PyObject *code, Py_ssize_t index, void *extra)`**

**`int PyUnstable_Code_SetExtra(PyObject *code, Py_ssize_t index, void *extra)`**

   Set the extra data stored under the given index to *extra*.
   Return 0 on success. Set an exception and return -1 on failure.

   New in version 3.6 as `_PyCode_SetExtra`

   Changed in version 3.12

     Renamed to `PyUnstable_Code_SetExtra`.
     The old private name is deprecated, but will be available until the API
     changes.

---
Source: Python documentation, https://docs.python.org/3/c-api/code.html. Licence: PSF License 2, examples 0BSD.
