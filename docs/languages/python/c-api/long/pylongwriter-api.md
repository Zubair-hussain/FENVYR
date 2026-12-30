# Integer Objects: PyLongWriter API

The `PyLongWriter` API can be used to import an integer.

New in version 3.14

**`PyLongWriter`**

   A Python `int` writer instance.

   The instance must be destroyed by `PyLongWriter_Finish` or
   `PyLongWriter_Discard`.

**`PyLongWriter* PyLongWriter_Create(int negative, Py_ssize_t ndigits, void **digits)`**

   Create a `PyLongWriter`.

   On success, allocate *\*digits* and return a writer.
   On error, set an exception and return `NULL`.

   *negative* is `1` if the number is negative, or `0` otherwise.

   *ndigits* is the number of digits in the *digits* array. It must be
   greater than 0.

   *digits* must not be NULL.

   After a successful call to this function, the caller should fill in the
   array of digits *digits* and then call `PyLongWriter_Finish` to get
   a Python `int`.
   The layout of *digits* is described by `PyLong_GetNativeLayout`.

   Digits must be in the range [`0`; `(1 << bits_per_digit) - 1`]
   (where the `PyLongLayout.bits_per_digit` is the number of bits
   per digit).
   Any unused most significant digits must be set to `0`.

   Alternately, call `PyLongWriter_Discard` to destroy the writer
   instance without creating an `int` object.

**`PyObject* PyLongWriter_Finish(PyLongWriter *writer)`**

   Finish a `PyLongWriter` created by `PyLongWriter_Create`.

   On success, return a Python `int` object.
   On error, set an exception and return `NULL`.

   The function takes care of normalizing the digits and converts the object
   to a compact integer if needed.

   The writer instance and the *digits* array are invalid after the call.

**`void PyLongWriter_Discard(PyLongWriter *writer)`**

   Discard a `PyLongWriter` created by `PyLongWriter_Create`.

   If *writer* is `NULL`, no operation is performed.

   The writer instance and the *digits* array are invalid after the call.

---
Source: Python documentation, https://docs.python.org/3/c-api/long.html. Licence: PSF License 2, examples 0BSD.
