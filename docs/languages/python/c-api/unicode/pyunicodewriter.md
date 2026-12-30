# Unicode Objects and Codecs: PyUnicodeWriter

The `PyUnicodeWriter` API can be used to create a Python `str`
object.

New in version 3.14

**`PyUnicodeWriter`**

   A Unicode writer instance.

   The instance must be destroyed by `PyUnicodeWriter_Finish` on
   success, or `PyUnicodeWriter_Discard` on error.

   The API is **not thread safe**. To share a writer with multiple threads, a
   critical section or a lock is needed.

**`PyUnicodeWriter* PyUnicodeWriter_Create(Py_ssize_t length)`**

   Create a Unicode writer instance.

   *length* must be greater than or equal to `0`.

   If *length* is greater than `0`, preallocate an internal buffer of
   *length* characters.

   Set an exception and return `NULL` on error.

**`PyObject* PyUnicodeWriter_Finish(PyUnicodeWriter *writer)`**

   Return the final Python `str` object and destroy the writer instance.

   Set an exception and return `NULL` on error.

   The writer instance is invalid after this call.

**`void PyUnicodeWriter_Discard(PyUnicodeWriter *writer)`**

   Discard the internal Unicode buffer and destroy the writer instance.

   If *writer* is `NULL`, no operation is performed.

   The writer instance is invalid after this call.

**`int PyUnicodeWriter_WriteChar(PyUnicodeWriter *writer, Py_UCS4 ch)`**

   Write the single Unicode character *ch* into *writer*.

   On success, return `0`.
   On error, set an exception, leave the writer unchanged, and return `-1`.

**`int PyUnicodeWriter_WriteUTF8(PyUnicodeWriter *writer, const char *str, Py_ssize_t size)`**

   Decode the string *str* from UTF-8 in strict mode and write the output into *writer*.

   *size* is the string length in bytes. If *size* is equal to `-1`, call
   `strlen(str)` to get the string length.

   On success, return `0`.
   On error, set an exception, leave the writer unchanged, and return `-1`.

   See also `PyUnicodeWriter_DecodeUTF8Stateful`.

**`int PyUnicodeWriter_WriteASCII(PyUnicodeWriter *writer, const char *str, Py_ssize_t size)`**

   Write the ASCII string *str* into *writer*.

   *size* is the string length in bytes. If *size* is equal to `-1`, call
   `strlen(str)` to get the string length.

   *str* must only contain ASCII characters. The behavior is undefined if
   *str* contains non-ASCII characters.

   On success, return `0`.
   On error, set an exception, leave the writer unchanged, and return `-1`.

**`int PyUnicodeWriter_WriteWideChar(PyUnicodeWriter *writer, const wchar_t *str, Py_ssize_t size)`**

   Write the wide string *str* into *writer*.

   *size* is a number of wide characters. If *size* is equal to `-1`, call
   `wcslen(str)` to get the string length.

   On success, return `0`.
   On error, set an exception, leave the writer unchanged, and return `-1`.

**`int PyUnicodeWriter_WriteUCS4(PyUnicodeWriter *writer, const Py_UCS4 *str, Py_ssize_t size)`**

   Write the UCS4 string *str* into *writer*.

   *size* is a number of UCS4 characters.

   All characters must be in range [U+0000; U+10ffff]. If the string contains
   invalid characters, the behavior is undefined.

   On success, return `0`.
   On error, set an exception, leave the writer unchanged, and return `-1`.

**`int PyUnicodeWriter_WriteStr(PyUnicodeWriter *writer, PyObject *obj)`**

   Call `PyObject_Str` on *obj* and write the output into *writer*.

   On success, return `0`.
   On error, set an exception, leave the writer unchanged, and return `-1`.

   To write a `str` subclass which overrides the `object.__str__`
   method, `PyUnicode_FromObject` can be used to get the original
   string.

**`int PyUnicodeWriter_WriteRepr(PyUnicodeWriter *writer, PyObject *obj)`**

   Call `PyObject_Repr` on *obj* and write the output into *writer*.

   If *obj* is `NULL`, write the string `"<NULL>"` into *writer*.

   On success, return `0`.
   On error, set an exception, leave the writer unchanged, and return `-1`.

   Changed in version 3.14.4

      Added support for `NULL`.

**`int PyUnicodeWriter_WriteSubstring(PyUnicodeWriter *writer, PyObject *str, Py_ssize_t start, Py_ssize_t end)`**

   Write the substring `str[start:end]` into *writer*.

   *str* must be Python `str` object. *start* must be greater than or
   equal to 0, and less than or equal to *end*. *end* must be less than or
   equal to *str* length.

   On success, return `0`.
   On error, set an exception, leave the writer unchanged, and return `-1`.

**`int PyUnicodeWriter_Format(PyUnicodeWriter *writer, const char *format, ...)`**

   Similar to `PyUnicode_FromFormat`, but write the output directly into *writer*.

   On success, return `0`.
   On error, set an exception, leave the writer unchanged, and return `-1`.

**`int PyUnicodeWriter_DecodeUTF8Stateful(PyUnicodeWriter *writer, const char *str, Py_ssize_t size, const char *errors, Py_ssize_t *consumed)`**

   Decode the string *str* from UTF-8 with *errors* error handler and write the
   output into *writer*.

   *size* is the string length in bytes. If *size* is equal to `-1`, call
   `strlen(str)` to get the string length.

   *errors* is an `error handler` name, such as
   `"replace"`. If *errors* is `NULL`, use the strict error handler.

   If *consumed* is not `NULL`, set *\*consumed* to the number of decoded
   bytes on success.
   If *consumed* is `NULL`, treat trailing incomplete UTF-8 byte sequences
   as an error.

   On success, return `0`.
   On error, set an exception, leave the writer unchanged, and return `-1`.

   See also `PyUnicodeWriter_WriteUTF8`.

---
Source: Python documentation, https://docs.python.org/3/c-api/unicode.html. Licence: PSF License 2, examples 0BSD.
