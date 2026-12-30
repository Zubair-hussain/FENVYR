# bz2 --- Support for bzip2 compression: One-shot (de)compression

**`compress(data, compresslevel=9)`**

   Compress *data*, a `bytes-like object`.

   *compresslevel*, if given, must be an integer between `1` and `9`. The
   default is `9`.

   For incremental compression, use a `BZ2Compressor` instead.

**`decompress(data)`**

   Decompress *data*, a `bytes-like object`.

   If *data* is the concatenation of multiple compressed streams, decompress
   all of the streams.

   For incremental decompression, use a `BZ2Decompressor` instead.

   Changed in version 3.3
      Support for multi-stream inputs was added.

---
Source: Python documentation, https://docs.python.org/3/library/bz2.html. Licence: PSF License 2, examples 0BSD.
