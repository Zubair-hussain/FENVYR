# string --- Common string operations: String constants

The constants defined in this module are:

**`ascii_letters`**

   The concatenation of the `ascii_lowercase` and `ascii_uppercase`
   constants described below.  This value is not locale-dependent.

**`ascii_lowercase`**

   The lowercase letters `'abcdefghijklmnopqrstuvwxyz'`.  This value is not
   locale-dependent and will not change.

**`ascii_uppercase`**

   The uppercase letters `'ABCDEFGHIJKLMNOPQRSTUVWXYZ'`.  This value is not
   locale-dependent and will not change.

**`digits`**

   The string `'0123456789'`.

**`hexdigits`**

   The string `'0123456789abcdefABCDEF'`.

**`octdigits`**

   The string `'01234567'`.

**`punctuation`**

   String of ASCII characters which are considered punctuation characters
   in the `C` locale: `!"#$%&'()*+,-./:;<=>?@[\]^_`{|}~`.

**`printable`**

   String of ASCII characters which are considered printable by Python.
   This is a combination of `digits`, `ascii_letters`,
   `punctuation`, and `whitespace`.

   **Note:**

      By design, `string.printable.isprintable()`
      returns `False`. In particular, `string.printable` is not
      printable in the POSIX sense (see `LC_CTYPE`).

**`whitespace`**

   A string containing all ASCII characters that are considered whitespace.
   This includes the characters space, tab, linefeed, return, formfeed, and
   vertical tab.

---
Source: Python documentation, https://docs.python.org/3/library/string.html. Licence: PSF License 2, examples 0BSD.
