# Bytes Objects: PyBytesWriter

The `PyBytesWriter` API can be used to create a Python `bytes`
object.

New in version 3.15

**`PyBytesWriter`**

   A bytes writer object.

   The API is **not thread safe**. To share a writer with multiple threads, a
   critical section or a lock is needed.

   The instance must be destroyed by `PyBytesWriter_Finish` on
   success, or `PyBytesWriter_Discard` on error.

---
Source: Python documentation, https://docs.python.org/3/c-api/bytes.html. Licence: PSF License 2, examples 0BSD.
