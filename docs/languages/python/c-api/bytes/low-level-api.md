# Bytes Objects: Low-level API

**`int PyBytesWriter_Resize(PyBytesWriter *writer, Py_ssize_t size)`**

   Resize the writer to *size* bytes. It can be used to enlarge or to
   shrink the writer.
   This function typically overallocates to achieve amortized performance when
   resizing multiple times.

   Newly allocated bytes are left uninitialized.

   On success, return `0`.
   On error, set an exception and return `-1`.

   *size* must be positive or zero.

**`int PyBytesWriter_Grow(PyBytesWriter *writer, Py_ssize_t grow)`**

   Resize the writer by adding *grow* bytes to the current writer size.
   This function typically overallocates to achieve amortized performance when
   resizing multiple times.

   Newly allocated bytes are left uninitialized.

   On success, return `0`.
   On error, set an exception and return `-1`.

   *grow* can be negative to shrink the writer.

**`void* PyBytesWriter_GrowAndUpdatePointer(PyBytesWriter *writer, Py_ssize_t size, void *buf)`**

   Similar to `PyBytesWriter_Grow`, but update also the *buf*
   pointer.

   The *buf* pointer is moved if the internal buffer is moved in memory.
   The *buf* relative position within the internal buffer is left
   unchanged.

   On error, set an exception and return `NULL`.

   *buf* must not be `NULL`.

   Function pseudo-code:

```python
Py_ssize_t pos = (char*)buf - (char*)PyBytesWriter_GetData(writer);
if (PyBytesWriter_Grow(writer, size) < 0) {
    return NULL;
}
return (char*)PyBytesWriter_GetData(writer) + pos;
```

---
Source: Python documentation, https://docs.python.org/3/c-api/bytes.html. Licence: PSF License 2, examples 0BSD.
