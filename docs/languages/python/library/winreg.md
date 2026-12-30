# winreg --- Windows registry access

**`winreg`**

**Source code:** `Modules/winreg.c`

--------------

These functions expose the Windows registry API to Python.  Instead of using an
integer as the registry handle, a `handle object` is used
to ensure that the handles are closed correctly, even if the programmer neglects
to explicitly close them.

Changed in version 3.3
   Several functions in this module used to raise a
   `WindowsError`, which is now an alias of `OSError`.

---
Source: Python documentation, https://docs.python.org/3/library/winreg.html. Licence: PSF License 2, examples 0BSD.
