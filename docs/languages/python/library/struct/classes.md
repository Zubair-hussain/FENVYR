# struct --- Interpret bytes as packed binary data: Classes

The `struct` module also defines the following type:

**`Struct(format)`**

   Return a new Struct object which writes and reads binary data according to
   the format string *format*.  Creating a `Struct` object once and calling its
   methods is more efficient than calling module-level functions with the
   same format since the format string is only compiled once.

   **Note:**

      The compiled versions of the most recent format strings passed to
      the module-level functions are cached, so programs that use only a few
      format strings needn't worry about reusing a single `Struct`
      instance.

   Compiled Struct objects support the following methods and attributes:

   **`pack(v1, v2, ...)`**

      Identical to the `pack` function, using the compiled format.
      (`len(result)` will equal `size`.)

   **`pack_into(buffer, offset, v1, v2, ...)`**

      Identical to the `pack_into` function, using the compiled format.

   **`unpack(buffer)`**

      Identical to the `unpack` function, using the compiled format.
      The buffer's size in bytes must equal `size`.

   **`unpack_from(buffer, offset=0)`**

      Identical to the `unpack_from` function, using the compiled format.
      The buffer's size in bytes, starting at position *offset*, must be at least
      `size`.

   **`iter_unpack(buffer)`**

      Identical to the `iter_unpack` function, using the compiled format.
      The buffer's size in bytes must be a multiple of `size`.

      New in version 3.4

   **`format`**

      The format string used to construct this Struct object.

      Changed in version 3.7
         The format string type is now `str` instead of `bytes`.

   **`size`**

      The calculated size of the struct (and hence of the bytes object produced
      by the `pack` method) corresponding to `format`.

   Changed in version 3.13 The *repr()* of structs has changed.  It
      is now:

         >>> Struct('i')
         Struct('i')

---
Source: Python documentation, https://docs.python.org/3/library/struct.html. Licence: PSF License 2, examples 0BSD.
