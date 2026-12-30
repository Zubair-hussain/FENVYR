# Unicode Objects and Codecs: Deprecated API

The following API is deprecated.

**`Py_UNICODE`**

   This is a typedef of `wchar_t`, which is a 16-bit type or 32-bit type
   depending on the platform.
   Please use `wchar_t` directly instead.

   Changed in version 3.3
      In previous versions, this was a 16-bit type or a 32-bit type depending on
      whether you selected a "narrow" or "wide" Unicode version of Python at
      build time.

**`int PyUnicode_READY(PyObject *unicode)`**

   Do nothing and return `0`.
   This API is kept only for backward compatibility, but there are no plans
   to remove it.

   New in version 3.3

   Deprecated since version 3.10
      This API does nothing since Python 3.12.
      Previously, this needed to be called for each string created using
      the old API (`PyUnicode_FromUnicode` or similar).

**`unsigned int PyUnicode_IS_READY(PyObject *unicode)`**

   Do nothing and return `1`.
   This API is kept only for backward compatibility, but there are no plans
   to remove it.

   New in version 3.3

   Deprecated since version 3.14
      This API does nothing since Python 3.12.
      Previously, this could be called to check if
      `PyUnicode_READY` is necessary.

### Mutating string objects

The following functions allow creating a blank string object of a given size,
then filling in its contents.
They are `soft deprecated`: they break the assumption that
strings are immutable, making them hard to use correctly.

Prefer using the `PyUnicodeWriter API`,
or one of the `PyUnicode_From*`
functions such as `PyUnicode_FromStringAndSize`.

If you do use the functions below, take care to not "use" such a string while
it is being modified.
In particular, before it's filled with its final contents, a string:

- must not be hashed,
- must not be `converted to UTF-8`,
  or another non-"canonical" representation,
- must not have its reference count changed,
- must not be accessed from another thread,
- must not be shared with code that might do one of the above.

This list is not exhaustive. Avoiding these uses is your responsibility;
Python does not always check these requirements.

**`PyObject* PyUnicode_New(Py_ssize_t size, Py_UCS4 maxchar)`**

   Create a new Unicode object.  *maxchar* should be the true maximum code point
   to be placed in the string.  As an approximation, it can be rounded up to the
   nearest value in the sequence 127, 255, 65535, 1114111.

   On error, set an exception and return `NULL`.

   See `pyunicode-new-mutating` for important warnings and caveats.

   New in version 3.3

      See `pyunicode-new-mutating`.

**`void PyUnicode_WRITE(int kind, void *data, \`**

                                     Py_ssize_t index, Py_UCS4 value)

   Write the code point *value* to the given zero-based *index* in a string.

   The *kind* value and *data* pointer must have been obtained from a
   string using `PyUnicode_KIND` and `PyUnicode_DATA`
   respectively. You must hold a reference to that string while calling
   `PyUnicode_WRITE`. All requirements of
   `PyUnicode_WriteChar` also apply.

   The function performs no checks for any of its requirements,
   and is intended for usage in loops.

   The owning string must not be "used" yet.
   See `pyunicode-new-mutating` for details.

   New in version 3.3

      Use the `PyUnicodeWriter API` instead.

**`Py_ssize_t PyUnicode_CopyCharacters(PyObject *to, \`**

                                                    Py_ssize_t to_start, \
                                                    PyObject *from, \
                                                    Py_ssize_t from_start, \
                                                    Py_ssize_t how_many)

   Copy characters from one Unicode object into another.  This function performs
   character conversion when necessary and falls back to `memcpy` if
   possible.  Returns `-1` and sets an exception on error, otherwise returns
   the number of copied characters.

   The destination string must not be "used" yet.
   See `pyunicode-new-mutating` for details.

   New in version 3.3

      Use the `PyUnicodeWriter API` instead.

**`int PyUnicode_Resize(PyObject **unicode, Py_ssize_t length);`**

   Resize a Unicode object *\*unicode* to the new *length* in code points.

   Try to resize the string in place (which is usually faster than allocating
   a new string and copying characters), or create a new string.

   *\*unicode* is modified to point to the new (resized) object and `0` is
   returned on success. Otherwise, `-1` is returned and an exception is set,
   and *\*unicode* is left untouched.

   The function doesn't check string content, the result may not be a
   string in canonical representation.

   *\*unicode* must not be "used" yet.
   See `pyunicode-new-mutating` for details.

      Use the `PyUnicodeWriter API` instead.

**`Py_ssize_t PyUnicode_Fill(PyObject *unicode, Py_ssize_t start, \`**

                        Py_ssize_t length, Py_UCS4 fill_char)

   Fill a string with a character: write *fill_char* into
   `unicode[start:start+length]`.

   Fail if *fill_char* is bigger than the string maximum character, or if the
   string has more than 1 reference.

   Return the number of written characters, or return `-1` and raise an
   exception on error.

   *unicode* must not be "used" yet.
   See `pyunicode-new-mutating` for details.

   New in version 3.3

      Use the `PyUnicodeWriter API` instead.

**`int PyUnicode_WriteChar(PyObject *unicode, Py_ssize_t index, \`**

                                        Py_UCS4 character)

   Write a *character* to the string *unicode* at the zero-based *index*.
   Return `0` on success, `-1` on error with an exception set.

   This function checks that *unicode* is a Unicode object, that the index is
   not out of bounds, and that the object's reference count is one.
   See `PyUnicode_WRITE` for a version that skips these checks,
   making them your responsibility.

   *unicode* must not be "used" yet.
   See `pyunicode-new-mutating` for details.

   New in version 3.3

      Use the `PyUnicodeWriter API` instead.

---
Source: Python documentation, https://docs.python.org/3/c-api/unicode.html. Licence: PSF License 2, examples 0BSD.
