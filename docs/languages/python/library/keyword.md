# keyword --- Testing for Python keywords

**`keyword`**

**Source code:** `Lib/keyword.py`

--------------

This module allows a Python program to determine if a string is a
`keyword` or `soft keyword`.

**`iskeyword(s)`**

   Return `True` if *s* is a Python `keyword`.

**`kwlist`**

   Sequence containing all the `keywords` defined for the
   interpreter.  If any keywords are defined to only be active when particular
   `__future__` statements are in effect, these will be included as well.

**`issoftkeyword(s)`**

   Return `True` if *s* is a Python `soft keyword`.

   New in version 3.9

**`softkwlist`**

   Sequence containing all the `soft keywords` defined for the
   interpreter.  If any soft keywords are defined to only be active when particular
   `__future__` statements are in effect, these will be included as well.

   New in version 3.9

---
Source: Python documentation, https://docs.python.org/3/library/keyword.html. Licence: PSF License 2, examples 0BSD.
