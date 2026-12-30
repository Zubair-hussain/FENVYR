# dbm --- Interfaces to Unix "databases": dbm.gnu --- GNU database manager

**`dbm.gnu`**

**Source code:** `Lib/dbm/gnu.py`

--------------

The `dbm.gnu` module provides an interface to the `GDBM (GNU dbm)`
library, similar to the `dbm.ndbm` module, but with additional
functionality like crash tolerance.

**Note:**

   The file formats created by `dbm.gnu` and `dbm.ndbm` are incompatible
   and can not be used interchangeably.

**`error`**

   Raised on `dbm.gnu`-specific errors, such as I/O errors. `KeyError` is
   raised for general mapping errors like specifying an incorrect key.

**`open_flags`**

   A string of characters the *flag* parameter of `dbm.gnu.open` supports.

**`GDBM_VERSION_INFO`**

   A named tuple containing the three components of the GDBM library
   version that was used for building the module:
   *major*, *minor*, and *patch*.
   All values are integers.
   The components can also be accessed by name,
   so `dbm.gnu.GDBM_VERSION_INFO[0]` is equivalent to
   `dbm.gnu.GDBM_VERSION_INFO.major` and so on.
   This may be different from the GDBM library actually used at runtime,
   which is available as `gdbm_version_info`.

   New in version 3.16

**`gdbm_version_info`**

   A named tuple containing the version of the GDBM library
   actually loaded by the interpreter,
   with the same fields as `GDBM_VERSION_INFO`.

   New in version 3.16

**`gdbm_version`**

   The release string of the GDBM library actually loaded by the interpreter,
   like `'GDBM version 1.26. 30/07/2025'`.

   New in version 3.16

**`open(filename, flag="r", mode=0o666, /)`**

   Open a GDBM database and return a `gdbm` object.

   :param filename:
      The database file to open.
   :type filename: `path-like object`

   :param str flag:
      * `'r'` (default): flag_r
      * `'w'`: flag_w
      * `'c'`: flag_c
      * `'n'`: flag_n

      The following additional characters may be appended
      to control how the database is opened:

      * `'f'`: Open the database in fast mode.
        Writes to the database will not be synchronized.
      * `'s'`: Synchronized mode.
        Changes to the database will be written immediately to the file.
      * `'u'`: Do not lock database.

      Not all flags are valid for all versions of GDBM.
      See the `open_flags` member for a list of supported flag characters.

   :param int mode:
      mode_param_doc

   :raises error:
      If an invalid *flag* argument is passed.

   Changed in version 3.11
      *filename* accepts a `path-like object`.

   `gdbm` objects behave similar to mutable `mappings`,
   but methods `items`, `values`, `pop`, `popitem`,
   and `update` are not supported,
   the `keys` method returns a list, and
   the `setdefault` method requires two arguments.
   It also supports a "closing" context manager via the `with` keyword.

   Changed in version 3.2
      Added the `get` and `setdefault` methods.

   Changed in version 3.13
      Added the `clear` method.

   The following methods are also provided:

   **`gdbm.close()`**

      Close the GDBM database.

   **`gdbm.firstkey()`**

      It's possible to loop over every key in the database using this method  and the
      `nextkey` method.  The traversal is ordered by GDBM's internal
      hash values, and won't be sorted by the key values.  This method returns
      the starting key.

   **`gdbm.nextkey(key)`**

      Returns the key that follows *key* in the traversal.  The following code prints
      every key in the database `db`, without having to create a list in memory that
      contains them all:

```python
k = db.firstkey()
while k is not None:
    print(k)
    k = db.nextkey(k)
```

   **`gdbm.reorganize()`**

      If you have carried out a lot of deletions and would like to shrink the space
      used by the GDBM file, this routine will reorganize the database.  `gdbm`
      objects will not shorten the length of a database file except by using this
      reorganization; otherwise, deleted file space will be kept and reused as new
      (key, value) pairs are added.

      **Note:**
         While reorganizing, as much as one time the size of the original database is required
         in free disk space. However, be aware that this factor changes for each `dbm` submodule.

   **`gdbm.sync()`**

      When the database has been opened in fast mode, this method forces any
      unwritten data to be written to the disk.

---
Source: Python documentation, https://docs.python.org/3/library/dbm.html. Licence: PSF License 2, examples 0BSD.
