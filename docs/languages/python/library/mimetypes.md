# mimetypes --- Map filenames to MIME types

**`mimetypes`**

**Source code:** `Lib/mimetypes.py`

--------------

The `mimetypes` module converts between a filename or URL and the MIME type
associated with the filename extension.  Conversions are provided from filename
to MIME type and from MIME type to filename extension; encodings are not
supported for the latter conversion.

The module provides one class and a number of convenience functions. The
functions are the normal interface to this module, but some applications may be
interested in the class as well.

The functions described below provide the primary interface for this module.  If
the module has not been initialized, they will call `init` if they rely on
the information `init` sets up.

**`guess_type(url, strict=True)`**

   Guess the type of a file based on its URL, given as a string.

   The return value is a tuple `(type, encoding)` where *type* is `None` if the
   type can't be guessed (missing or unknown suffix) or a string of the form
   `'type/subtype'`, usable for a MIME `content-type` header.

   *encoding* is `None` for no encoding or the name of the program used to encode
   (e.g. `compress` or `gzip`). The encoding is suitable for use
   as a `Content-Encoding` header, **not** as a
   `Content-Transfer-Encoding` header. The mappings are table driven.
   Encoding suffixes are case-sensitive. Suffix mappings and type suffixes are
   first tried case-sensitively, then case-insensitively.

   The optional *strict* argument is a flag specifying whether the list of known MIME types
   is limited to only the official types [registered with IANA](https://www.iana.org/assignments/media-types/media-types.xhtml).
   However, the behavior of this module also depends on the underlying operating
   system. Only file types recognized by the OS or explicitly registered with
   Python's internal database can be identified. When *strict* is `True` (the
   default), only the IANA types are supported; when *strict* is `False`, some
   additional non-standard but commonly used MIME types are also recognized.

   Changed in version 3.8
      Added support for *url* being a `path-like object`.

      Passing a file path (or path-like object) instead of a URL.
      Use `guess_file_type` instead.
      This has been soft deprecated since version 3.13.

**`guess_file_type(path, *, strict=True)`**

   Guess the type of a file based on its path, given by *path*.
   Similar to the `guess_type` function, but accepts a path instead of URL.
   Path can be a string, a bytes object or a `path-like object`.

   New in version 3.13

**`guess_all_extensions(type, strict=True)`**

   Guess the extensions for a file based on its MIME type, given by *type*. The
   return value is a list of strings giving all possible filename extensions,
   including the leading dot (`'.'`).  The extensions are not guaranteed to have
   been associated with any particular data stream, but would be mapped to the MIME
   type *type* by `guess_type` and `guess_file_type`.

   The optional *strict* argument has the same meaning as with the `guess_type` function.

**`guess_extension(type, strict=True)`**

   Guess the extension for a file based on its MIME type, given by *type*. The
   return value is a string giving a filename extension, including the leading dot
   (`'.'`).  The extension is not guaranteed to have been associated with any
   particular data stream, but would be mapped to the MIME type *type* by
   `guess_type` and `guess_file_type`.
   If no extension can be guessed for *type*, `None` is returned.

   The optional *strict* argument has the same meaning as with the `guess_type` function.

Some additional functions and data items are available for controlling the
behavior of the module.

**`init(files=None)`**

   Initialize the internal data structures.  If given, *files* must be a sequence
   of file names which should be used to augment the default type map.  If omitted,
   the file names to use are taken from `knownfiles`; on Windows, the
   current registry settings are loaded.  Each file named in *files* or
   `knownfiles` takes precedence over those named before it.  Calling
   `init` repeatedly is allowed.

   Specifying an empty list for *files* will prevent the system defaults from
   being applied: only the well-known values will be present from a built-in list.

   If *files* is `None` the internal data structure is completely rebuilt to its
   initial default value. This is a stable operation and will produce the same results
   when called multiple times.

   Changed in version 3.2
      Previously, Windows registry settings were ignored.

**`read_mime_types(file)`**

   Load the type map given in the file named by *file*, if it exists.  *file*
   must be a string specifying the name of the file to read.  The type map is
   returned as a dictionary mapping file extensions, including the leading dot
   (`'.'`), to strings of the form `'type/subtype'`.  If the file does not
   exist or cannot be read, `None` is returned.

**`add_type(type, ext, strict=True)`**

   Add a mapping from the MIME type *type* to the extension *ext*. When the
   extension is already known, the new type will replace the old one. When the type
   is already known the extension will be added to the list of known extensions.
   Valid extensions are empty or start with a `'.'`.

   Registered lower-case extensions are matched case-insensitively.

   When *strict* is `True` (the default), the mapping will be added to the
   official MIME types, otherwise to the non-standard ones.

   Deprecated since version 3.14
      *ext* values that do not start with `'.'` are deprecated.

   Changed in version 3.16
      *ext* now must start with `'.'`. Otherwise `ValueError` is raised.

**`inited`**

   Flag indicating whether or not the global data structures have been initialized.
   This is set to `True` by `init`.

**`knownfiles`**

   List of type map file names commonly installed.  These files are typically named
   `mime.types` and are installed in different locations by different
   packages.

**`suffix_map`**

   Dictionary mapping suffixes to suffixes.  This is used to allow recognition of
   encoded files for which the encoding and the type are indicated by the same
   extension.  For example, the `.tgz` extension is mapped to `.tar.gz`
   to allow the encoding and type to be recognized separately.

**`encodings_map`**

   Dictionary mapping filename extensions to encoding types.

**`types_map`**

   Dictionary mapping filename extensions to MIME types.

**`common_types`**

   Dictionary mapping filename extensions to non-standard, but commonly found MIME
   types.

An example usage of the module:

```python
>>> import mimetypes
>>> mimetypes.init()
>>> mimetypes.knownfiles
['/etc/mime.types', '/etc/httpd/mime.types', ... ]
>>> mimetypes.suffix_map['.tgz']
'.tar.gz'
>>> mimetypes.encodings_map['.gz']
'gzip'
>>> mimetypes.types_map['.tar']
'application/x-tar'
```

---
Source: Python documentation, https://docs.python.org/3/library/mimetypes.html. Licence: PSF License 2, examples 0BSD.
