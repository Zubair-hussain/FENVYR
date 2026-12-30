# mimetypes --- Map filenames to MIME types: MimeTypes objects

The `MimeTypes` class may be useful for applications which may want more
than one MIME-type database; it provides an interface similar to the one of the
`mimetypes` module.

**`MimeTypes(filenames=(), strict=True)`**

   This class represents a MIME-types database.  By default, it provides access to
   the same database as the rest of this module. The initial database is created from
   Python's built-in MIME type tables. It may be extended by loading additional
   `mime.types`\ -style files into the database using the `read` or
   `readfp` methods.  The mapping dictionaries may also be cleared before
   loading additional data if the default data is not desired.

   The optional *filenames* parameter can be used to cause additional files to be
   loaded "on top" of the default database.

   **`MimeTypes.suffix_map`**

      Dictionary mapping suffixes to suffixes.  This is used to allow recognition of
      encoded files for which the encoding and the type are indicated by the same
      extension.  For example, the `.tgz` extension is mapped to `.tar.gz`
      to allow the encoding and type to be recognized separately.
      This is initialized with some predefined values.

   **`MimeTypes.encodings_map`**

      Dictionary mapping filename extensions to encoding types.
      This is initialized with some predefined values.

   **`MimeTypes.types_map`**

      Tuple containing two dictionaries, mapping filename extensions to MIME types:
      the first dictionary is for the non-standards types and the second one is for
      the standard types.
      They are initialized with some predefined values and MIME type
      information loaded from files specified by the *filenames* argument.

   **`MimeTypes.types_map_inv`**

      Tuple containing two dictionaries, mapping MIME types to a list of filename
      extensions: the first dictionary is for the non-standards types and the
      second one is for the standard types.
      They are initialized with some predefined values and MIME type
      information loaded from files specified by the *filenames* argument.

   **`MimeTypes.guess_extension(type, strict=True)`**

      Similar to the `guess_extension` function, using the tables stored as part
      of the object.

   **`MimeTypes.guess_type(url, strict=True)`**

      Similar to the `guess_type` function, using the tables stored as part of
      the object.

         Passing a file path (or path-like object) instead of a URL.
         Use `guess_file_type` instead.
         This has been soft deprecated since version 3.13.

   **`MimeTypes.guess_file_type(path, *, strict=True)`**

      Similar to the `guess_file_type` function, using the tables stored
      as part of the object.

      New in version 3.13

   **`MimeTypes.guess_all_extensions(type, strict=True)`**

      Similar to the `guess_all_extensions` function, using the tables stored
      as part of the object.

   **`MimeTypes.read(filename, strict=True)`**

      Load MIME information from a file named *filename*.  This uses `readfp` to
      parse the file.

      If *strict* is `True`, information will be added to list of standard types,
      else to the list of non-standard types.

   **`MimeTypes.readfp(fp, strict=True)`**

      Load MIME type information from an open file *fp*.  The file must have the format of
      the standard `mime.types` files.

      If *strict* is `True`, information will be added to the list of standard
      types, else to the list of non-standard types.

   **`MimeTypes.read_windows_registry(strict=True)`**

      Load MIME type information from the Windows registry.

      If *strict* is `True`, information will be added to the list of standard
      types, else to the list of non-standard types.

      New in version 3.2

   **`MimeTypes.add_type(type, ext, strict=True)`**

      Add a mapping from the MIME type *type* to the extension *ext*.
      Valid extensions start with a '.' or are empty. When the
      extension is already known, the new type will replace the old one. When the type
      is already known the extension will be added to the list of known extensions.

      Registered lower-case extensions are matched case-insensitively.

      When *strict* is `True` (the default), the mapping will be added to the
      official MIME types, otherwise to the non-standard ones.

      Deprecated since version 3.14
         *ext* values that do not start with `'.'` are deprecated.

      Changed in version 3.16
         *ext* now must start with `'.'`. Otherwise `ValueError` is raised.

---
Source: Python documentation, https://docs.python.org/3/library/mimetypes.html. Licence: PSF License 2, examples 0BSD.
