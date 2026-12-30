# compression.zstd --- Compression compatible with the Zstandard format: Miscellaneous

**`get_frame_info(frame_buffer)`**

   Retrieve a `FrameInfo` object containing metadata about a Zstandard
   frame. Frames contain metadata related to the compressed data they hold.

**`FrameInfo`**

   Metadata related to a Zstandard frame.

   **`decompressed_size`**

      The size of the decompressed contents of the frame.

   **`dictionary_id`**

      An integer representing the Zstandard dictionary ID needed for
      decompressing the frame. `0` means the dictionary ID was not
      recorded in the frame header. This may mean that a Zstandard dictionary
      is not needed, or that the ID of a required dictionary was not recorded.

**`COMPRESSION_LEVEL_DEFAULT`**

   The default compression level for Zstandard: `3`.

Information about the version of the zstd library in use is available through
the following constants:

**`ZSTD_VERSION`**

   The version string of the zstd library that was used for building the module.
   This may be different from the zstd library actually used at runtime, which
   is available as `zstd_version`.

   New in version 3.16

**`zstd_version`**

   The version string of the zstd library actually loaded by the interpreter.

**`ZSTD_VERSION_INFO`**

   A named tuple containing the three components of the zstd library
   version that was used for building the module:
   *major*, *minor*, and *patch*.  All values are integers.
   The components can also be accessed by name, so `zstd.ZSTD_VERSION_INFO[0]`
   is equivalent to `zstd.ZSTD_VERSION_INFO.major` and so on.
   This may be different from the zstd library actually used at runtime, which
   is available as `zstd_version_info`.

   New in version 3.16

**`zstd_version_info`**

   A named tuple containing the version of the zstd library
   actually loaded by the interpreter,
   with the same fields as `ZSTD_VERSION_INFO`.

   Changed in version 3.16
      It is now a named tuple.

---
Source: Python documentation, https://docs.python.org/3/library/compression.zstd.html. Licence: PSF License 2, examples 0BSD.
