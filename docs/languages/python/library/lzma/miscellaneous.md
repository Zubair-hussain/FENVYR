# lzma --- Compression using the LZMA algorithm: Miscellaneous

**`is_check_supported(check)`**

   Return `True` if the given integrity check is supported on this system.

   `CHECK_NONE` and `CHECK_CRC32` are always supported.
   `CHECK_CRC64` and `CHECK_SHA256` may be unavailable if you are
   using a version of `liblzma` that was compiled with a limited
   feature set.

Information about the version of the lzma library in use is available through
the following constants:

**`LZMA_VERSION`**

   The version string of the lzma library that was used for building the module.
   This may be different from the lzma library actually used at runtime, which
   is available as `lzma_version`.

   New in version 3.16

**`lzma_version`**

   The version string of the lzma library actually loaded by the interpreter.

   New in version 3.16

**`LZMA_VERSION_INFO`**

   A named tuple containing the four components of the lzma library
   version that was used for building the module:
   *major*, *minor*, *patch*, and *stability*.
   All values except *stability* are integers; *stability* is `'alpha'`,
   `'beta'`, or `'stable'`.
   The components can also be accessed by name, so `lzma.LZMA_VERSION_INFO[0]`
   is equivalent to `lzma.LZMA_VERSION_INFO.major` and so on.
   This may be different from the lzma library actually used at runtime, which
   is available as `lzma_version_info`.

   New in version 3.16

**`lzma_version_info`**

   A named tuple containing the version of the lzma library
   actually loaded by the interpreter,
   with the same fields as `LZMA_VERSION_INFO`.

   New in version 3.16

---
Source: Python documentation, https://docs.python.org/3/library/lzma.html. Licence: PSF License 2, examples 0BSD.
