# String conversion and formatting: Character classification and conversion

The following macros provide locale-independent (unlike the C standard library
`ctype.h`) character classification and conversion.
The argument must be a signed or unsigned `char`.

**`Py_ISALNUM(c)`**

   Return true if the character *c* is an alphanumeric character.

**`Py_ISALPHA(c)`**

   Return true if the character *c* is an alphabetic character (`a-z` and `A-Z`).

**`Py_ISDIGIT(c)`**

   Return true if the character *c* is a decimal digit (`0-9`).

**`Py_ISLOWER(c)`**

   Return true if the character *c* is a lowercase ASCII letter (`a-z`).

**`Py_ISUPPER(c)`**

   Return true if the character *c* is an uppercase ASCII letter (`A-Z`).

**`Py_ISSPACE(c)`**

   Return true if the character *c* is a whitespace character (space, tab,
   carriage return, newline, vertical tab, or form feed).

**`Py_ISXDIGIT(c)`**

   Return true if the character *c* is a hexadecimal digit (`0-9`, `a-f`, and
   `A-F`).

**`Py_TOLOWER(c)`**

   Return the lowercase equivalent of the character *c*.

**`Py_TOUPPER(c)`**

   Return the uppercase equivalent of the character *c*.

---
Source: Python documentation, https://docs.python.org/3/c-api/conversion.html. Licence: PSF License 2, examples 0BSD.
