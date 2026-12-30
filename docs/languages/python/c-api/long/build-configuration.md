# Integer Objects: Build configuration

**`PYLONG_BITS_IN_DIGIT`**

   The number of bits in each digit of CPython's native representation of
   integers.
   The value can currently be either `30` (the default) or `15`,
   selected with `--enable-big-digits` when building Python.

   To access the native representation of integers, use
   `PyLong_GetNativeLayout` and its
   `PyLongLayout.bits_per_digit` member instead.

---
Source: Python documentation, https://docs.python.org/3/c-api/long.html. Licence: PSF License 2, examples 0BSD.
