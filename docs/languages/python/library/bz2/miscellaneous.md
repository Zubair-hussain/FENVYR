# bz2 --- Support for bzip2 compression: Miscellaneous

Information about the version of the bzip2 compression library
actually loaded by the interpreter is available through the following
constants.
The version used for building the module is not available,
because the bzip2 library does not provide it.

**`bzlib_version`**

   The version string of the bzip2 compression library
   actually loaded by the interpreter.

   New in version 3.16

**`bzlib_version_info`**

   A named tuple containing the three components of the bzip2 compression
   library version actually loaded by the interpreter:
   *major*, *minor*, and *patch*.  All values are integers.
   The components can also be accessed by name, so `bz2.bzlib_version_info[0]`
   is equivalent to `bz2.bzlib_version_info.major` and so on.

   New in version 3.16

---
Source: Python documentation, https://docs.python.org/3/library/bz2.html. Licence: PSF License 2, examples 0BSD.
