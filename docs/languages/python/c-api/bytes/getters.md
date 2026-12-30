# Bytes Objects: Getters

**`Py_ssize_t PyBytesWriter_GetSize(PyBytesWriter *writer)`**

   Get the writer size.

   The function does not invalidate pointers returned by
   `PyBytesWriter_GetData`.

   The function cannot fail.

**`void* PyBytesWriter_GetData(PyBytesWriter *writer)`**

   Get the writer data: start of the internal buffer.

   The pointer remains valid until a `PyBytesWriter` function other
   than `PyBytesWriter_GetData` or `PyBytesWriter_GetSize` is
   called on *writer*.

   The function cannot fail.

---
Source: Python documentation, https://docs.python.org/3/c-api/bytes.html. Licence: PSF License 2, examples 0BSD.
