# msvcrt --- Useful routines from the MS VC++ runtime

**`msvcrt`**

**Source code:** `Modules/msvcrtmodule.c`

--------------

These functions provide access to some useful capabilities on Windows platforms.
Some higher-level modules use these functions to build the Windows
implementations of their services. For example, the `getpass` module uses
this in the implementation of the `getpass.getpass` function.

Further documentation on these functions can be found in the Platform API
documentation.

The module implements both the normal and wide char variants of the console I/O
api. The normal API deals only with ASCII characters and is of limited use
for internationalized applications. The wide char API should be used where
ever possible.

Changed in version 3.3
   Operations in this module now raise `OSError` where `IOError`
   was raised.

---
Source: Python documentation, https://docs.python.org/3/library/msvcrt.html. Licence: PSF License 2, examples 0BSD.
