# dbm --- Interfaces to Unix "databases"

**`dbm`**

**Source code:** `Lib/dbm/__init__.py`

--------------

`dbm` is a generic interface to variants of the DBM database:

* `dbm.sqlite3`
* `dbm.gnu`
* `dbm.ndbm`

If none of these modules are installed, the
slow-but-simple implementation in module `dbm.dumb` will be used. There
is a [third party interface](https://www.jcea.es/programacion/pybsddb.htm) to
the Oracle Berkeley DB.

**Note:**
   None of the underlying modules will automatically shrink the disk space used by
   the database file. However, `dbm.sqlite3`, `dbm.gnu` and `dbm.dumb`
   provide a `reorganize` method that can be used for this purpose.

**`error`**

   A tuple containing the exceptions that can be raised by each of the supported
   modules, with a unique exception also named `dbm.error` as the first
   item --- the latter is used when `dbm.error` is raised.

**`whichdb(filename)`**

   This function attempts to guess which of the several simple database modules
   available --- `dbm.sqlite3`, `dbm.gnu`, `dbm.ndbm`,
   or `dbm.dumb` --- should be used to open a given file.

   Return one of the following values:

   * `None` if the file can't be opened because it's unreadable or doesn't exist
   * the empty string (`''`) if the file's format can't be guessed
   * a string containing the required module name, such as `'dbm.ndbm'` or `'dbm.gnu'`

   Changed in version 3.11
      *filename* accepts a `path-like object`.

**`open(file, flag='r', mode=0o666)`**

   Open a database and return the corresponding database object.

   :param file:
      The database file to open.

      If the database file already exists, the `whichdb` function is used to
      determine its type and the appropriate module is used; if it does not exist,
      the first submodule listed above that can be imported is used.
   :type file: `path-like object`

   :param str flag:
      * `'r'` (default): flag_r
      * `'w'`: flag_w
      * `'c'`: flag_c
      * `'n'`: flag_n

   :param int mode:
      mode_param_doc

   Changed in version 3.11
      *file* accepts a `path-like object`.

The object returned by `dbm.open` supports the basic
functionality of mutable `mappings`;
keys and their corresponding values can be stored, retrieved, and
deleted, and iteration, the `in` operator and methods `keys`,
`get`, `setdefault` and `clear` are available.
The `keys` method returns a list instead of a view object.
The `setdefault` method requires two arguments.

Key and values are always stored as `bytes`. This means that when
strings are used they are implicitly converted to the default encoding before
being stored. For detailed information about accepted types, see
`dbm-key-value-types`.

These objects also support being used in a `with` statement, which
will automatically close them when done.

Changed in version 3.2
   `get` and `setdefault` methods are now available for all
   `dbm` backends.

Changed in version 3.4
   Added native support for the context management protocol to the objects
   returned by `dbm.open`.

Changed in version 3.8
   Deleting a key from a read-only database raises a database module specific exception
   instead of `KeyError`.

Changed in version 3.13
   `clear` methods are now available for all `dbm` backends.

---
Source: Python documentation, https://docs.python.org/3/library/dbm.html. Licence: PSF License 2, examples 0BSD.
