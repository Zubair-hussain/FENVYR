# dbm --- Interfaces to Unix "databases": dbm.ndbm --- New Database Manager

**`dbm.ndbm`**

**Source code:** `Lib/dbm/ndbm.py`

--------------

The `dbm.ndbm` module provides an interface to the
`NDBM (New Database Manager)` library.
This module can be used with the "classic" NDBM interface or the
`GDBM (GNU dbm)` compatibility interface.

**Note:**

   The file formats created by `dbm.gnu` and `dbm.ndbm` are incompatible
   and can not be used interchangeably.

**Warning:**

   The NDBM library shipped as part of macOS has an undocumented limitation on the
   size of values, which can result in corrupted database files
   when storing values larger than this limit. Reading such corrupted files can
   result in a hard crash (segmentation fault).

**`error`**

   Raised on `dbm.ndbm`-specific errors, such as I/O errors. `KeyError` is raised
   for general mapping errors like specifying an incorrect key.

**`library`**

   Name of the NDBM implementation library used:
   `'GNU gdbm'`, `'Berkeley DB'` or `'ndbm'`.

   Changed in version 3.16
      The value is `'ndbm'` for a classic NDBM library.
      It was `'GNU gdbm'` before.

**`GDBM_VERSION_INFO`**

          gdbm_version_info
          gdbm_version

   Information about the GDBM library in use,
   with the same meaning as the constants of the same names in `dbm.gnu`.
   Only available if `library` is `'GNU gdbm'`.

   New in version 3.16

**`BDB_VERSION`**

   The version string of the Berkeley DB library that was used for building
   the module, like `'Berkeley DB 5.3.28: (September  9, 2013)'`.
   This may be different from the Berkeley DB library actually used at runtime,
   which is available as `bdb_version`.
   Only available if `library` is `'Berkeley DB'`.

   New in version 3.16

**`bdb_version`**

   The version string of the Berkeley DB library actually loaded by the
   interpreter.
   Only available if `library` is `'Berkeley DB'`.

   New in version 3.16

**`BDB_VERSION_INFO`**

   A named tuple containing the three components of the Berkeley DB library
   version that was used for building the module:
   *major*, *minor*, and *patch*.
   All values are integers.
   The components can also be accessed by name,
   so `dbm.ndbm.BDB_VERSION_INFO[0]` is equivalent to
   `dbm.ndbm.BDB_VERSION_INFO.major` and so on.
   This may be different from the Berkeley DB library actually used at runtime,
   which is available as `bdb_version_info`.
   Only available if `library` is `'Berkeley DB'`.

   New in version 3.16

**`bdb_version_info`**

   A named tuple containing the version of the Berkeley DB library
   actually loaded by the interpreter,
   with the same fields as `BDB_VERSION_INFO`.
   Only available if `library` is `'Berkeley DB'`.

   New in version 3.16

**`open(filename, flag="r", mode=0o666, /)`**

   Open an NDBM database and return an `ndbm` object.

   :param filename:
      The basename of the database file
      (without the `.dir` or `.pag` extensions).
   :type filename: `path-like object`

   :param str flag:
      * `'r'` (default): flag_r
      * `'w'`: flag_w
      * `'c'`: flag_c
      * `'n'`: flag_n

   :param int mode:
      mode_param_doc

   Changed in version 3.11
      Accepts `path-like object` for filename.

   `ndbm` objects behave similar to mutable `mappings`,
   but methods `items`, `values`, `pop`, `popitem`,
   and `update` are not supported,
   the `keys` method returns a list, and
   the `setdefault` method requires two arguments.
   It also supports a "closing" context manager via the `with` keyword.

   Changed in version 3.2
      Added the `get` and `setdefault` methods.

   Changed in version 3.13
      Added the `clear` method.

   The following method is also provided:

   **`ndbm.close()`**

      Close the NDBM database.

---
Source: Python documentation, https://docs.python.org/3/library/dbm.html. Licence: PSF License 2, examples 0BSD.
