# lzma --- Compression using the LZMA algorithm

**`lzma`**

New in version 3.3

**Source code:** `Lib/lzma.py`

--------------

This module provides classes and convenience functions for compressing and
decompressing data using the LZMA compression algorithm. Also included is a file
interface supporting the `.xz` and legacy `.lzma` file formats used by the
`xz` utility, as well as raw compressed streams.

The interface provided by this module is very similar to that of the `bz2`
module. Note that `LZMAFile` and `bz2.BZ2File` are *not*
thread-safe, so if you need to use a single `LZMAFile` instance
from multiple threads, it is necessary to protect it with a lock.

**`LZMAError`**

   This exception is raised when an error occurs during compression or
   decompression, or while initializing the compressor/decompressor state.

---
Source: Python documentation, https://docs.python.org/3/library/lzma.html. Licence: PSF License 2, examples 0BSD.
