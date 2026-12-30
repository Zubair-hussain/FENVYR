# Bytes Objects: High-level API

**`int PyBytesWriter_WriteBytes(PyBytesWriter *writer, const void *bytes, Py_ssize_t size)`**

   Grow the *writer* internal buffer by *size* bytes,
   write *size* bytes of *bytes* at the *writer* end,
   and add *size* to the *writer* size.

   If *size* is equal to `-1`, call `strlen(bytes)` to get the
   string length.

   On success, return `0`.
   On error, set an exception and return `-1`.

**`int PyBytesWriter_Format(PyBytesWriter *writer, const char *format, ...)`**

   Similar to `PyBytes_FromFormat`, but write the output directly at
   the writer end. Grow the writer internal buffer on demand. Then add the
   written size to the writer size.

   On success, return `0`.
   On error, set an exception and return `-1`.

---
Source: Python documentation, https://docs.python.org/3/c-api/bytes.html. Licence: PSF License 2, examples 0BSD.
