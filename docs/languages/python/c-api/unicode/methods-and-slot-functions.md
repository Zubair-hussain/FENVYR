# Unicode Objects and Codecs: Methods and Slot Functions

The following APIs are capable of handling Unicode objects and strings on input
(we refer to them as strings in the descriptions) and return Unicode objects or
integers as appropriate.

They all return `NULL` or `-1` if an exception occurs.

**`PyObject* PyUnicode_Concat(PyObject *left, PyObject *right)`**

   Concat two strings giving a new Unicode string.

**`PyObject* PyUnicode_Split(PyObject *unicode, PyObject *sep, Py_ssize_t maxsplit)`**

   Split a string giving a list of Unicode strings.  If *sep* is `NULL`, splitting
   will be done at all whitespace substrings.  Otherwise, splits occur at the given
   separator.  At most *maxsplit* splits will be done.  If negative, no limit is
   set.  Separators are not included in the resulting list.

   On error, return `NULL` with an exception set.

   Equivalent to `str.split`.

**`PyObject* PyUnicode_RSplit(PyObject *unicode, PyObject *sep, Py_ssize_t maxsplit)`**

   Similar to `PyUnicode_Split`, but splitting will be done beginning
   at the end of the string.

   On error, return `NULL` with an exception set.

   Equivalent to `str.rsplit`.

**`PyObject* PyUnicode_Splitlines(PyObject *unicode, int keepends)`**

   Split a Unicode string at line breaks, returning a list of Unicode strings.
   CRLF is considered to be one line break.  If *keepends* is `0`, the Line break
   characters are not included in the resulting strings.

**`PyObject* PyUnicode_Partition(PyObject *unicode, PyObject *sep)`**

   Split a Unicode string at the first occurrence of *sep*, and return
   a 3-tuple containing the part before the separator, the separator itself,
   and the part after the separator. If the separator is not found,
   return a 3-tuple containing the string itself, followed by two empty strings.

   *sep* must not be empty.

   On error, return `NULL` with an exception set.

   Equivalent to `str.partition`.

**`PyObject* PyUnicode_RPartition(PyObject *unicode, PyObject *sep)`**

   Similar to `PyUnicode_Partition`, but split a Unicode string at the
   last occurrence of *sep*. If the separator is not found, return a 3-tuple
   containing two empty strings, followed by the string itself.

   *sep* must not be empty.

   On error, return `NULL` with an exception set.

   Equivalent to `str.rpartition`.

**`PyObject* PyUnicode_Join(PyObject *separator, PyObject *seq)`**

   Join a sequence of strings using the given *separator* and return the resulting
   Unicode string.

**`Py_ssize_t PyUnicode_Tailmatch(PyObject *unicode, PyObject *substr, \`**

                        Py_ssize_t start, Py_ssize_t end, int direction)

   Return `1` if *substr* matches `unicode[start:end]` at the given tail end
   (*direction* == `-1` means to do a prefix match, *direction* == `1` a suffix match),
   `0` otherwise. Return `-1` if an error occurred.

**`Py_ssize_t PyUnicode_Find(PyObject *unicode, PyObject *substr, \`**

                               Py_ssize_t start, Py_ssize_t end, int direction)

   Return the first position of *substr* in `unicode[start:end]` using the given
   *direction* (*direction* == `1` means to do a forward search, *direction* == `-1` a
   backward search).  The return value is the index of the first match; a value of
   `-1` indicates that no match was found, and `-2` indicates that an error
   occurred and an exception has been set.

**`Py_ssize_t PyUnicode_FindChar(PyObject *unicode, Py_UCS4 ch, \`**

                               Py_ssize_t start, Py_ssize_t end, int direction)

   Return the first position of the character *ch* in `unicode[start:end]` using
   the given *direction* (*direction* == `1` means to do a forward search,
   *direction* == `-1` a backward search).  The return value is the index of the
   first match; a value of `-1` indicates that no match was found, and `-2`
   indicates that an error occurred and an exception has been set.

   New in version 3.3

   Changed in version 3.7
      *start* and *end* are now adjusted to behave like `unicode[start:end]`.

**`Py_ssize_t PyUnicode_Count(PyObject *unicode, PyObject *substr, \`**

                               Py_ssize_t start, Py_ssize_t end)

   Return the number of non-overlapping occurrences of *substr* in
   `unicode[start:end]`.  Return `-1` if an error occurred.

**`PyObject* PyUnicode_Replace(PyObject *unicode, PyObject *substr, \`**

                              PyObject *replstr, Py_ssize_t maxcount)

   Replace at most *maxcount* occurrences of *substr* in *unicode* with *replstr* and
   return the resulting Unicode object. *maxcount* == `-1` means replace all
   occurrences.

**`int PyUnicode_Compare(PyObject *left, PyObject *right)`**

   Compare two strings and return `-1`, `0`, `1` for less than, equal, and greater than,
   respectively.

   This function returns `-1` upon failure, so one should call
   `PyErr_Occurred` to check for errors.

   **See also:**

      The `PyUnicode_Equal` function.

**`int PyUnicode_Equal(PyObject *a, PyObject *b)`**

   Test if two strings are equal:

   * Return `1` if *a* is equal to *b*.
   * Return `0` if *a* is not equal to *b*.
   * Set a `TypeError` exception and return `-1` if *a* or *b* is not a
     `str` object.

   The function always succeeds if *a* and *b* are `str` objects.

   The function works for `str` subclasses, but does not honor custom
   `__eq__()` method.

   **See also:**

      The `PyUnicode_Compare` function.

   New in version 3.14

**`int PyUnicode_EqualToUTF8AndSize(PyObject *unicode, const char *string, Py_ssize_t size)`**

   Compare a Unicode object with a char buffer which is interpreted as
   being UTF-8 or ASCII encoded and return true (`1`) if they are equal,
   or false (`0`) otherwise.
   If the Unicode object contains surrogate code points
   (`U+D800` - `U+DFFF`) or the C string is not valid UTF-8,
   false (`0`) is returned.

   This function does not raise exceptions.

   New in version 3.13

**`int PyUnicode_EqualToUTF8(PyObject *unicode, const char *string)`**

   Similar to `PyUnicode_EqualToUTF8AndSize`, but compute *string*
   length using `strlen`.
   If the Unicode object contains null characters, false (`0`) is returned.

   New in version 3.13

**`int PyUnicode_CompareWithASCIIString(PyObject *unicode, const char *string)`**

   Compare a Unicode object, *unicode*, with *string* and return `-1`, `0`, `1` for less
   than, equal, and greater than, respectively. It is best to pass only
   ASCII-encoded strings, but the function interprets the input string as
   ISO-8859-1 if it contains non-ASCII characters.

   This function does not raise exceptions.

**`PyObject* PyUnicode_RichCompare(PyObject *left,  PyObject *right, int op)`**

   Rich compare two Unicode strings and return one of the following:

   * `NULL` in case an exception was raised
   * `Py_True` or `Py_False` for successful comparisons
   * `Py_NotImplemented` in case the type combination is unknown

   Possible values for *op* are `Py_GT`, `Py_GE`, `Py_EQ`,
   `Py_NE`, `Py_LT`, and `Py_LE`.

**`PyObject* PyUnicode_Format(PyObject *format, PyObject *args)`**

   Return a new string object from *format* and *args*; this is analogous to
   `format % args`.

**`int PyUnicode_Contains(PyObject *unicode, PyObject *substr)`**

   Check whether *substr* is contained in *unicode* and return true or false
   accordingly.

   *substr* has to coerce to a one element Unicode string. `-1` is returned
   if there was an error.

**`void PyUnicode_InternInPlace(PyObject **p_unicode)`**

   Intern the argument `*p_unicode` in place.  The argument must be the address of a
   pointer variable pointing to a Python Unicode string object.  If there is an
   existing interned string that is the same as `*p_unicode`, it sets `*p_unicode` to
   it (releasing the reference to the old string object and creating a new
   `strong reference` to the interned string object), otherwise it leaves
   `*p_unicode` alone and interns it.

   (Clarification: even though there is a lot of talk about references, think
   of this function as reference-neutral. You must own the object you pass in;
   after the call you no longer own the passed-in reference, but you newly own
   the result.)

   This function never raises an exception.
   On error, it leaves its argument unchanged without interning it.

   Instances of subclasses of `str` may not be interned, that is,
   `PyUnicode_CheckExact(*p_unicode)` must be true. If it is not,
   then -- as with any other error -- the argument is left unchanged.

   Note that interned strings are not “immortal”.
   You must keep a reference to the result to benefit from interning.

**`PyObject* PyUnicode_InternFromString(const char *str)`**

   A combination of `PyUnicode_FromString` and
   `PyUnicode_InternInPlace`, meant for statically allocated strings.

   Return a new ("owned") reference to either a new Unicode string object
   that has been interned, or an earlier interned string object with the
   same value.

   Python may keep a reference to the result, or make it `immortal`,
   preventing it from being garbage-collected promptly.
   For interning an unbounded number of different strings, such as ones coming
   from user input, prefer calling `PyUnicode_FromString` and
   `PyUnicode_InternInPlace` directly.

**`unsigned int PyUnicode_CHECK_INTERNED(PyObject *str)`**

   Return a non-zero value if *str* is interned, zero if not.
   The *str* argument must be a string; this is not checked.
   This function always succeeds.

   **CPython detail:**

      A non-zero return value may carry additional information
      about *how* the string is interned.
      The meaning of such non-zero values, as well as each specific string's
      intern-related details, may change between CPython versions.

---
Source: Python documentation, https://docs.python.org/3/c-api/unicode.html. Licence: PSF License 2, examples 0BSD.
