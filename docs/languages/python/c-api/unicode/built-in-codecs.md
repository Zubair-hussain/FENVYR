# Unicode Objects and Codecs: Built-in Codecs

Python provides a set of built-in codecs which are written in C for speed. All of
these codecs are directly usable via the following functions.

Many of the following APIs take two arguments encoding and errors, and they
have the same semantics as the ones of the built-in `str` string object
constructor.

Setting encoding to `NULL` causes the default encoding to be used
which is UTF-8.  The file system calls should use
`PyUnicode_FSConverter` for encoding file names. This uses the
`filesystem encoding and error handler` internally.

Error handling is set by errors which may also be set to `NULL` meaning to use
the default handling defined for the codec.  Default error handling for all
built-in codecs is "strict" (`ValueError` is raised).

The codecs all use a similar interface.  Only deviations from the following
generic ones are documented for simplicity.

### Generic Codecs

The following macro is provided:

**`Py_UNICODE_REPLACEMENT_CHARACTER`**

   The Unicode code point `U+FFFD` (replacement character).

   This Unicode character is used as the replacement character during
   decoding if the *errors* argument is set to "replace".

These are the generic codec APIs:

**`PyObject* PyUnicode_Decode(const char *str, Py_ssize_t size, \`**

                              const char *encoding, const char *errors)

   Create a Unicode object by decoding *size* bytes of the encoded string *str*.
   *encoding* and *errors* have the same meaning as the parameters of the same name
   in the `str` built-in function.  The codec to be used is looked up
   using the Python codec registry.  Return `NULL` if an exception was raised by
   the codec.

**`PyObject* PyUnicode_AsEncodedString(PyObject *unicode, \`**

                              const char *encoding, const char *errors)

   Encode a Unicode object and return the result as Python bytes object.
   *encoding* and *errors* have the same meaning as the parameters of the same
   name in the Unicode `str.encode` method. The codec to be used is looked up
   using the Python codec registry. Return `NULL` if an exception was raised by
   the codec.

### UTF-8 Codecs

These are the UTF-8 codec APIs:

**`PyObject* PyUnicode_DecodeUTF8(const char *str, Py_ssize_t size, const char *errors)`**

   Create a Unicode object by decoding *size* bytes of the UTF-8 encoded string
   *str*. Return `NULL` if an exception was raised by the codec.

**`PyObject* PyUnicode_DecodeUTF8Stateful(const char *str, Py_ssize_t size, \`**

                              const char *errors, Py_ssize_t *consumed)

   If *consumed* is `NULL`, behave like `PyUnicode_DecodeUTF8`. If
   *consumed* is not `NULL`, trailing incomplete UTF-8 byte sequences will not be
   treated as an error. Those bytes will not be decoded and the number of bytes
   that have been decoded will be stored in *consumed*.

**`PyObject* PyUnicode_AsUTF8String(PyObject *unicode)`**

   Encode a Unicode object using UTF-8 and return the result as Python bytes
   object.  Error handling is "strict".  Return `NULL` if an exception was
   raised by the codec.

   The function fails if the string contains surrogate code points
   (`U+D800` - `U+DFFF`).

**`const char* PyUnicode_AsUTF8AndSize(PyObject *unicode, Py_ssize_t *size)`**

   Return a pointer to the UTF-8 encoding of the Unicode object, and
   store the size of the encoded representation (in bytes) in *size*.  The
   *size* argument can be `NULL`; in this case no size will be stored.  The
   returned buffer always has an extra null byte appended (not included in
   *size*), regardless of whether there are any other null code points.

   On error, set an exception, set *size* to `-1` (if it's not NULL) and
   return `NULL`.

   The function fails if the string contains surrogate code points
   (`U+D800` - `U+DFFF`).

   This caches the UTF-8 representation of the string in the Unicode object, and
   subsequent calls will return a pointer to the same buffer.  The caller is not
   responsible for deallocating the buffer. The buffer is deallocated and
   pointers to it become invalid when the Unicode object is garbage collected.

   New in version 3.3

   Changed in version 3.7
      The return type is now `const char *` rather than `char *`.

   Changed in version 3.10
      This function is a part of the `limited API`.

**`const char* PyUnicode_AsUTF8(PyObject *unicode)`**

   As `PyUnicode_AsUTF8AndSize`, but does not store the size.

   **Warning:**

      This function does not have any special behavior for
      [null characters](https://en.wikipedia.org/wiki/Null_character) embedded within
      *unicode*. As a result, strings containing null characters will remain in the returned
      string, which some C functions might interpret as the end of the string, leading to
      truncation. If truncation is an issue, it is recommended to use `PyUnicode_AsUTF8AndSize`
      instead.

   New in version 3.3

   Changed in version 3.7
      The return type is now `const char *` rather than `char *`.

### UTF-32 Codecs

These are the UTF-32 codec APIs:

**`PyObject* PyUnicode_DecodeUTF32(const char *str, Py_ssize_t size, \`**

                              const char *errors, int *byteorder)

   Decode *size* bytes from a UTF-32 encoded buffer string and return the
   corresponding Unicode object.  *errors* (if non-`NULL`) defines the error
   handling. It defaults to "strict".

   If *byteorder* is non-`NULL`, the decoder starts decoding using the given byte
   order:

```python
*byteorder == -1: little endian
*byteorder == 0:  native order
*byteorder == 1:  big endian
```

   If `*byteorder` is zero, and the first four bytes of the input data are a
   byte order mark (BOM), the decoder switches to this byte order and the BOM is
   not copied into the resulting Unicode string.  If `*byteorder` is `-1` or
   `1`, any byte order mark is copied to the output.

   After completion, *\*byteorder* is set to the current byte order at the end
   of input data.

   If *byteorder* is `NULL`, the codec starts in native order mode.

   Return `NULL` if an exception was raised by the codec.

**`PyObject* PyUnicode_DecodeUTF32Stateful(const char *str, Py_ssize_t size, \`**

                              const char *errors, int *byteorder, Py_ssize_t *consumed)

   If *consumed* is `NULL`, behave like `PyUnicode_DecodeUTF32`. If
   *consumed* is not `NULL`, `PyUnicode_DecodeUTF32Stateful` will not treat
   trailing incomplete UTF-32 byte sequences (such as a number of bytes not divisible
   by four) as an error. Those bytes will not be decoded and the number of bytes
   that have been decoded will be stored in *consumed*.

**`PyObject* PyUnicode_AsUTF32String(PyObject *unicode)`**

   Return a Python byte string using the UTF-32 encoding in native byte
   order. The string always starts with a BOM mark.  Error handling is "strict".
   Return `NULL` if an exception was raised by the codec.

### UTF-16 Codecs

These are the UTF-16 codec APIs:

**`PyObject* PyUnicode_DecodeUTF16(const char *str, Py_ssize_t size, \`**

                              const char *errors, int *byteorder)

   Decode *size* bytes from a UTF-16 encoded buffer string and return the
   corresponding Unicode object.  *errors* (if non-`NULL`) defines the error
   handling. It defaults to "strict".

   If *byteorder* is non-`NULL`, the decoder starts decoding using the given byte
   order:

```python
*byteorder == -1: little endian
*byteorder == 0:  native order
*byteorder == 1:  big endian
```

   If `*byteorder` is zero, and the first two bytes of the input data are a
   byte order mark (BOM), the decoder switches to this byte order and the BOM is
   not copied into the resulting Unicode string.  If `*byteorder` is `-1` or
   `1`, any byte order mark is copied to the output (where it will result in
   either a `\ufeff` or a `\ufffe` character).

   After completion, `*byteorder` is set to the current byte order at the end
   of input data.

   If *byteorder* is `NULL`, the codec starts in native order mode.

   Return `NULL` if an exception was raised by the codec.

**`PyObject* PyUnicode_DecodeUTF16Stateful(const char *str, Py_ssize_t size, \`**

                              const char *errors, int *byteorder, Py_ssize_t *consumed)

   If *consumed* is `NULL`, behave like `PyUnicode_DecodeUTF16`. If
   *consumed* is not `NULL`, `PyUnicode_DecodeUTF16Stateful` will not treat
   trailing incomplete UTF-16 byte sequences (such as an odd number of bytes or a
   split surrogate pair) as an error. Those bytes will not be decoded and the
   number of bytes that have been decoded will be stored in *consumed*.

**`PyObject* PyUnicode_AsUTF16String(PyObject *unicode)`**

   Return a Python byte string using the UTF-16 encoding in native byte
   order. The string always starts with a BOM mark.  Error handling is "strict".
   Return `NULL` if an exception was raised by the codec.

### UTF-7 Codecs

These are the UTF-7 codec APIs:

**`PyObject* PyUnicode_DecodeUTF7(const char *str, Py_ssize_t size, const char *errors)`**

   Create a Unicode object by decoding *size* bytes of the UTF-7 encoded string
   *str*.  Return `NULL` if an exception was raised by the codec.

**`PyObject* PyUnicode_DecodeUTF7Stateful(const char *str, Py_ssize_t size, \`**

                              const char *errors, Py_ssize_t *consumed)

   If *consumed* is `NULL`, behave like `PyUnicode_DecodeUTF7`.  If
   *consumed* is not `NULL`, trailing incomplete UTF-7 base-64 sections will not
   be treated as an error.  Those bytes will not be decoded and the number of
   bytes that have been decoded will be stored in *consumed*.

### Unicode-Escape Codecs

These are the "Unicode Escape" codec APIs:

**`PyObject* PyUnicode_DecodeUnicodeEscape(const char *str, \`**

                              Py_ssize_t size, const char *errors)

   Create a Unicode object by decoding *size* bytes of the Unicode-Escape encoded
   string *str*.  Return `NULL` if an exception was raised by the codec.

**`PyObject* PyUnicode_AsUnicodeEscapeString(PyObject *unicode)`**

   Encode a Unicode object using Unicode-Escape and return the result as a
   bytes object.  Error handling is "strict".  Return `NULL` if an exception was
   raised by the codec.

### Raw-Unicode-Escape Codecs

These are the "Raw Unicode Escape" codec APIs:

**`PyObject* PyUnicode_DecodeRawUnicodeEscape(const char *str, \`**

                              Py_ssize_t size, const char *errors)

   Create a Unicode object by decoding *size* bytes of the Raw-Unicode-Escape
   encoded string *str*.  Return `NULL` if an exception was raised by the codec.

**`PyObject* PyUnicode_AsRawUnicodeEscapeString(PyObject *unicode)`**

   Encode a Unicode object using Raw-Unicode-Escape and return the result as
   a bytes object.  Error handling is "strict".  Return `NULL` if an exception
   was raised by the codec.

### Latin-1 Codecs

These are the Latin-1 codec APIs: Latin-1 corresponds to the first 256 Unicode
ordinals and only these are accepted by the codecs during encoding.

**`PyObject* PyUnicode_DecodeLatin1(const char *str, Py_ssize_t size, const char *errors)`**

   Create a Unicode object by decoding *size* bytes of the Latin-1 encoded string
   *str*.  Return `NULL` if an exception was raised by the codec.

**`PyObject* PyUnicode_AsLatin1String(PyObject *unicode)`**

   Encode a Unicode object using Latin-1 and return the result as Python bytes
   object.  Error handling is "strict".  Return `NULL` if an exception was
   raised by the codec.

### ASCII Codecs

These are the ASCII codec APIs.  Only 7-bit ASCII data is accepted. All other
codes generate errors.

**`PyObject* PyUnicode_DecodeASCII(const char *str, Py_ssize_t size, const char *errors)`**

   Create a Unicode object by decoding *size* bytes of the ASCII encoded string
   *str*.  Return `NULL` if an exception was raised by the codec.

**`PyObject* PyUnicode_AsASCIIString(PyObject *unicode)`**

   Encode a Unicode object using ASCII and return the result as Python bytes
   object.  Error handling is "strict".  Return `NULL` if an exception was
   raised by the codec.

### Character Map Codecs

This codec is special in that it can be used to implement many different codecs
(and this is in fact what was done to obtain most of the standard codecs
included in the `encodings` package). The codec uses mappings to encode and
decode characters.  The mapping objects provided must support the
`object.__getitem__` mapping interface; dictionaries and sequences work well.

These are the mapping codec APIs:

**`PyObject* PyUnicode_DecodeCharmap(const char *str, Py_ssize_t length, \`**

                              PyObject *mapping, const char *errors)

   Create a Unicode object by decoding *size* bytes of the encoded string *str*
   using the given *mapping* object.  Return `NULL` if an exception was raised
   by the codec.

   If *mapping* is `NULL`, Latin-1 decoding will be applied.  Else
   *mapping* must map bytes ordinals (integers in the range from 0 to 255)
   to Unicode strings, integers (which are then interpreted as Unicode
   ordinals) or `None`.  Unmapped data bytes -- ones which cause a
   `LookupError`, as well as ones which get mapped to `None`,
   `0xFFFE` or `'\ufffe'`, are treated as undefined mappings and cause
   an error.

**`PyObject* PyUnicode_AsCharmapString(PyObject *unicode, PyObject *mapping)`**

   Encode a Unicode object using the given *mapping* object and return the
   result as a bytes object.  Error handling is "strict".  Return `NULL` if an
   exception was raised by the codec.

   The *mapping* object must map Unicode ordinal integers to bytes objects,
   integers in the range from 0 to 255 or `None`.  Unmapped character
   ordinals (ones which cause a `LookupError`) as well as mapped to
   `None` are treated as "undefined mapping" and cause an error.

The following codec API is special in that maps Unicode to Unicode.

**`PyObject* PyUnicode_Translate(PyObject *unicode, PyObject *table, const char *errors)`**

   Translate a string by applying a character mapping table to it and return the
   resulting Unicode object. Return `NULL` if an exception was raised by the
   codec.

   The mapping table must map Unicode ordinal integers to Unicode ordinal integers
   or `None` (causing deletion of the character).

   Mapping tables need only provide the `object.__getitem__` interface; dictionaries
   and sequences work well.  Unmapped character ordinals (ones which cause a
   `LookupError`) are left untouched and are copied as-is.

   *errors* has the usual meaning for codecs. It may be `NULL` which indicates to
   use the default error handling.

### MBCS codecs for Windows

These are the MBCS codec APIs. They are currently only available on Windows and
use the Win32 MBCS converters to implement the conversions.  Note that MBCS (or
DBCS) is a class of encodings, not just one.  The target encoding is defined by
the user settings on the machine running the codec.

**`PyObject* PyUnicode_DecodeMBCS(const char *str, Py_ssize_t size, const char *errors)`**

   Create a Unicode object by decoding *size* bytes of the MBCS encoded string *str*.
   Return `NULL` if an exception was raised by the codec.

**`PyObject* PyUnicode_DecodeMBCSStateful(const char *str, Py_ssize_t size, \`**

                              const char *errors, Py_ssize_t *consumed)

   If *consumed* is `NULL`, behave like `PyUnicode_DecodeMBCS`. If
   *consumed* is not `NULL`, `PyUnicode_DecodeMBCSStateful` will not decode
   trailing lead byte and the number of bytes that have been decoded will be stored
   in *consumed*.

**`PyObject* PyUnicode_DecodeCodePageStateful(int code_page, const char *str, \`**

                              Py_ssize_t size, const char *errors, Py_ssize_t *consumed)

   Similar to `PyUnicode_DecodeMBCSStateful`, except uses the code page
   specified by *code_page*.

**`PyObject* PyUnicode_AsMBCSString(PyObject *unicode)`**

   Encode a Unicode object using MBCS and return the result as Python bytes
   object.  Error handling is "strict".  Return `NULL` if an exception was
   raised by the codec.

**`PyObject* PyUnicode_EncodeCodePage(int code_page, PyObject *unicode, const char *errors)`**

   Encode the Unicode object using the specified code page and return a Python
   bytes object.  Return `NULL` if an exception was raised by the codec. Use
   `CP_ACP` code page to get the MBCS encoder.

   New in version 3.3

---
Source: Python documentation, https://docs.python.org/3/c-api/unicode.html. Licence: PSF License 2, examples 0BSD.
