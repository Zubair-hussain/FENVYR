# Bytes Objects: Create, Finish, Discard

**`PyBytesWriter* PyBytesWriter_Create(Py_ssize_t size)`**

   Create a `PyBytesWriter` to write *size* bytes.

   If *size* is greater than zero, allocate *size* bytes, and set the
   writer size to *size*. The caller is responsible to write *size*
   bytes using `PyBytesWriter_GetData`.
   This function does not overallocate.

   On error, set an exception and return `NULL`.

   *size* must be positive or zero.

**`PyObject* PyBytesWriter_Finish(PyBytesWriter *writer)`**

   Finish a `PyBytesWriter` created by
   `PyBytesWriter_Create`.

   On success, return a Python `bytes` object.
   On error, set an exception and return `NULL`.

   The writer instance is invalid after the call in any case.
   No API can be called on the writer after `PyBytesWriter_Finish`.

**`PyObject* PyBytesWriter_FinishWithSize(PyBytesWriter *writer, Py_ssize_t size)`**

   Similar to `PyBytesWriter_Finish`, but resize the writer
   to *size* bytes before creating the `bytes` object.

**`PyObject* PyBytesWriter_FinishWithPointer(PyBytesWriter *writer, void *buf)`**

   Similar to `PyBytesWriter_Finish`, but resize the writer
   using *buf* pointer before creating the `bytes` object.

   Set an exception and return `NULL` if *buf* pointer is outside the
   internal buffer bounds.

   Function pseudo-code:

```python
Py_ssize_t size = (char*)buf - (char*)PyBytesWriter_GetData(writer);
return PyBytesWriter_FinishWithSize(writer, size);
```

**`void PyBytesWriter_Discard(PyBytesWriter *writer)`**

   Discard a `PyBytesWriter` created by `PyBytesWriter_Create`.

   Do nothing if *writer* is `NULL`.

   The writer instance is invalid after the call.
   No API can be called on the writer after `PyBytesWriter_Discard`.

---
Source: Python documentation, https://docs.python.org/3/c-api/bytes.html. Licence: PSF License 2, examples 0BSD.
