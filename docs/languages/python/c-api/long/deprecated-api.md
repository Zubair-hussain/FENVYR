# Integer Objects: Deprecated API

These macros are `soft deprecated`. They describe parameters
of the internal representation of `PyLongObject` instances.

Use `PyLong_GetNativeLayout` instead, along with `PyLong_Export`
to read integer data or `PyLongWriter` to write it.
These currently use the same layout, but are designed to continue working correctly
even if CPython's internal integer representation changes.

**`PyLong_SHIFT`**

   This is equivalent to `PyLongLayout.bits_per_digit` in
   the output of `PyLong_GetNativeLayout`.

**`PyLong_BASE`**

   This is currently equivalent to `1 << PyLong_SHIFT`.

**`PyLong_MASK`**

   This is currently equivalent to `(1 << PyLong_SHIFT) - 1`

---
Source: Python documentation, https://docs.python.org/3/c-api/long.html. Licence: PSF License 2, examples 0BSD.
