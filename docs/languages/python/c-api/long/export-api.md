# Integer Objects: Export API

New in version 3.14

**`PyLongLayout`**

   Layout of an array of "digits" ("limbs" in the GMP terminology), used to
   represent absolute value for arbitrary precision integers.

   Use `PyLong_GetNativeLayout` to get the native layout of Python
   `int` objects, used internally for integers with "big enough"
   absolute value.

   See also `sys.int_info` which exposes similar information in Python.

   **`uint8_t bits_per_digit`**

      Bits per digit. For example, a 15 bit digit means that bits 0-14 contain
      meaningful information.

   **`uint8_t digit_size`**

      Digit size in bytes. For example, a 15 bit digit will require at least 2
      bytes.

   **`int8_t digits_order`**

      Digits order:

      - `1` for most significant digit first
      - `-1` for least significant digit first

   **`int8_t digit_endianness`**

      Digit endianness:

      - `1` for most significant byte first (big endian)
      - `-1` for least significant byte first (little endian)

**`const PyLongLayout* PyLong_GetNativeLayout(void)`**

   Get the native layout of Python `int` objects.

   See the `PyLongLayout` structure.

   The function must not be called before Python initialization nor after
   Python finalization. The returned layout is valid until Python is
   finalized. The layout is the same for all Python sub-interpreters
   in a process, and so it can be cached.

**`PyLongExport`**

   Export of a Python `int` object.

   There are two cases:

   * If `digits` is `NULL`, only use the `value` member.
   * If `digits` is not `NULL`, use `negative`,
     `ndigits` and `digits` members.

   **`int64_t value`**

      The native integer value of the exported `int` object.
      Only valid if `digits` is `NULL`.

   **`uint8_t negative`**

      `1` if the number is negative, `0` otherwise.
      Only valid if `digits` is not `NULL`.

   **`Py_ssize_t ndigits`**

      Number of digits in `digits` array.
      Only valid if `digits` is not `NULL`.

   **`const void *digits`**

      Read-only array of unsigned digits. Can be `NULL`.

**`int PyLong_Export(PyObject *obj, PyLongExport *export_long)`**

   Export a Python `int` object.

   *export_long* must point to a `PyLongExport` structure allocated
   by the caller. It must not be `NULL`.

   On success, fill in *\*export_long* and return `0`.
   On error, set an exception and return `-1`.

   `PyLong_FreeExport` must be called when the export is no longer
   needed.

    **CPython detail:**
        This function always succeeds if *obj* is a Python `int` object
        or a subclass.

**`void PyLong_FreeExport(PyLongExport *export_long)`**

   Release the export *export_long* created by `PyLong_Export`.

   **CPython detail:**
      Calling `PyLong_FreeExport` is optional if *export_long->digits*
      is `NULL`.

---
Source: Python documentation, https://docs.python.org/3/c-api/long.html. Licence: PSF License 2, examples 0BSD.
